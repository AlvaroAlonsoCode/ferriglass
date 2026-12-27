use egui::Rect;

pub(crate) struct Item {
    pub rect: Rect,
    pub glass: bool,
    /// Glass that mirrors the page also looks here, outside its own rectangle.
    pub reads: Option<Rect>,
}

/// Groups shapes so that glass can be drawn with as few background captures as possible.
///
/// Glass in batch `n` samples everything in the batches before it. Only overlapping shapes
/// have to keep their order, so a long list of glass cards still needs a single capture.
pub(crate) fn assign(items: &[Item], max: u32) -> Vec<u32> {
    let mut raised: Vec<(Rect, u32)> = Vec::new();
    let mut bounds = Rect::NOTHING;
    items
        .iter()
        .map(|item| {
            let mut below = 0;
            for area in [Some(item.rect), item.reads].into_iter().flatten() {
                if bounds.intersects(area) {
                    let batches = raised.iter().filter(|(rect, _)| rect.intersects(area));
                    below = batches.map(|(_, batch)| *batch).fold(below, u32::max);
                }
            }
            let batch = if item.glass {
                (below + 1).min(max)
            } else {
                below
            };
            if batch > 0 {
                // Whatever is painted later where a mirror looks must not show up in it.
                for area in [Some(item.rect), item.reads].into_iter().flatten() {
                    raised.push((area, batch));
                    bounds |= area;
                }
            }
            batch
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    fn item(x: f32, size: f32, glass: bool) -> Item {
        Item {
            rect: Rect::from_min_size(pos2(x, 0.0), vec2(size, size)),
            glass,
            reads: None,
        }
    }

    #[test]
    fn separate_cards_share_a_batch() {
        let items = [
            item(0.0, 1000.0, false),
            item(0.0, 100.0, true),
            item(10.0, 20.0, true),
            item(200.0, 100.0, true),
            item(210.0, 20.0, true),
        ];
        assert_eq!(assign(&items, 4), [0, 1, 2, 1, 2]);
    }

    #[test]
    fn content_on_glass_stays_above_it() {
        let items = [
            item(0.0, 100.0, true),
            item(10.0, 20.0, false),
            item(500.0, 20.0, false),
        ];
        assert_eq!(assign(&items, 4), [1, 1, 0]);
    }

    #[test]
    fn deep_stacks_stop_at_the_limit() {
        let items: Vec<_> = (0..5).map(|_| item(0.0, 100.0, true)).collect();
        assert_eq!(assign(&items, 3), [1, 2, 3, 3, 3]);
    }

    #[test]
    fn a_mirror_leaves_out_what_is_painted_after_it() {
        let mirror = Item {
            reads: Some(item(100.0, 100.0, false).rect),
            ..item(0.0, 100.0, true)
        };
        let items = [
            item(100.0, 300.0, false),
            mirror,
            item(120.0, 20.0, false),
            item(300.0, 20.0, false),
        ];
        assert_eq!(assign(&items, 4), [0, 1, 1, 0]);
    }
}
