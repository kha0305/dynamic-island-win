use super::*;

impl IslandRenderer {
    pub(super) unsafe fn draw_app_notification(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &RenderFrameInput<'_>,
    ) {
        let Some(notif) = input.app_notification else {
            return;
        };
        let p = virtual_pill_anchored(input.pill, 424.0, 108.0, false);
        let text_primary = self.brushes.text_primary.clone();
        let text_secondary = self.brushes.text_secondary.clone();
        let skin_rgb = boost_accent_for_readability([
            notif.accent_rgb[0] as f32 / 255.0,
            notif.accent_rgb[1] as f32 / 255.0,
            notif.accent_rgb[2] as f32 / 255.0,
        ]);
        let skin_brush = self.brushes.anti_accent.clone();
        unsafe {
            skin_brush.SetColor(&D2D1_COLOR_F {
                r: skin_rgb[0],
                g: skin_rgb[1],
                b: skin_rgb[2],
                a: 1.0,
            });
        }

        // Vertical accent bar on the left tinted with the notifying app's skin color.
        let accent_bar = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: p.left + 8.0,
                top: p.top + 16.0,
                right: p.left + 11.2,
                bottom: p.top + p.height - 16.0,
            },
            radiusX: 1.6,
            radiusY: 1.6,
        };
        unsafe {
            skin_brush.SetOpacity(0.85);
            canvas.ctx.FillRoundedRectangle(&accent_bar, &skin_brush);
            skin_brush.SetOpacity(1.0);
        }

        // Rounded 24x24 app icon on the left side of the title row.
        let icon_rect = D2D_RECT_F {
            left: p.left + 18.0,
            top: p.top + 11.0,
            right: p.left + 42.0,
            bottom: p.top + 35.0,
        };
        let icon_round = D2D1_ROUNDED_RECT {
            rect: icon_rect,
            radiusX: 6.5,
            radiusY: 6.5,
        };
        if let Some(cached) = self
            .notif_icons
            .iter()
            .find(|e| e.aumid.eq_ignore_ascii_case(&notif.aumid))
            && cached.size_px.0 > 0
            && cached.size_px.1 > 0
        {
            let mat = bitmap_rect_transform(
                0.0,
                0.0,
                cached.size_px.0 as f32,
                cached.size_px.1 as f32,
                icon_rect,
            );
            unsafe {
                cached.brush.SetTransform(&mat);
                cached.brush.SetOpacity(1.0);
                canvas.ctx.FillRoundedRectangle(&icon_round, &cached.brush);
                canvas
                    .ctx
                    .DrawRoundedRectangle(&icon_round, &self.brushes.card_border, 0.8, None);
            }
        } else {
            let dot = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: icon_rect.left + 7.5,
                    top: icon_rect.top + 7.5,
                    right: icon_rect.right - 7.5,
                    bottom: icon_rect.bottom - 7.5,
                },
                radiusX: 4.5,
                radiusY: 4.5,
            };
            unsafe {
                canvas
                    .ctx
                    .FillRoundedRectangle(&icon_round, &self.brushes.surface_card);
                canvas
                    .ctx
                    .DrawRoundedRectangle(&icon_round, &skin_brush, 1.0, None);
                canvas.ctx.FillRoundedRectangle(&dot, &skin_brush);
            }
        }

        let has_next = input.app_notif_total > 1;
        let name_right = if has_next {
            p.left + p.width - 104.0
        } else {
            p.left + p.width - 46.0
        };
        unsafe {
            self.draw_text(
                canvas,
                &notif.app_name,
                TextFormatSlot::SmallLeft,
                &skin_brush,
                UiRectDip {
                    left: p.left + 49.0,
                    top: p.top + 11.0,
                    right: name_right,
                    bottom: p.top + 35.0,
                },
            );
        }

        fill_app_notification_hitboxes(p, has_next, &mut self.hitbox_scratch);
        let count = self.hitbox_scratch.len();
        for idx in 0..count {
            let hb = self.hitbox_scratch[idx];
            let hovered = input.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::AppNotifNext => {
                    let card = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: hb.rect.left,
                            top: hb.rect.top,
                            right: hb.rect.right,
                            bottom: hb.rect.bottom,
                        },
                        radiusX: hb.rect.height() * 0.5,
                        radiusY: hb.rect.height() * 0.5,
                    };
                    let fill = if hovered {
                        &self.brushes.surface_hover
                    } else {
                        &self.brushes.surface_card
                    };
                    let label = format!(
                        "{}/{}",
                        input.app_notif_index + 1,
                        input.app_notif_total
                    );
                    unsafe {
                        canvas.ctx.FillRoundedRectangle(&card, fill);
                        canvas.ctx.DrawRoundedRectangle(
                            &card,
                            &self.brushes.card_border,
                            0.8,
                            None,
                        );
                        self.draw_text(
                            canvas,
                            &label,
                            TextFormatSlot::Small,
                            &text_primary,
                            hb.rect,
                        );
                    }
                }
                UiAction::AppNotifDismiss => {
                    let btn = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: hb.rect.left,
                            top: hb.rect.top,
                            right: hb.rect.right,
                            bottom: hb.rect.bottom,
                        },
                        radiusX: hb.rect.height() * 0.5,
                        radiusY: hb.rect.height() * 0.5,
                    };
                    let fill = if hovered {
                        &self.brushes.danger_hover
                    } else {
                        &self.brushes.surface_card
                    };
                    let cx = (hb.rect.left + hb.rect.right) * 0.5;
                    let cy = (hb.rect.top + hb.rect.bottom) * 0.5;
                    let r = 3.6;
                    unsafe {
                        canvas.ctx.FillRoundedRectangle(&btn, fill);
                        canvas.ctx.DrawLine(
                            Vector2 { X: cx - r, Y: cy - r },
                            Vector2 { X: cx + r, Y: cy + r },
                            &text_primary,
                            1.6,
                            Some(&self.icons.round_stroke),
                        );
                        canvas.ctx.DrawLine(
                            Vector2 { X: cx + r, Y: cy - r },
                            Vector2 { X: cx - r, Y: cy + r },
                            &text_primary,
                            1.6,
                            Some(&self.icons.round_stroke),
                        );
                    }
                }
                UiAction::AppNotifOpen => {
                    if hovered {
                        let hover_card = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: hb.rect.left,
                                top: hb.rect.top,
                                right: hb.rect.right,
                                bottom: hb.rect.bottom,
                            },
                            radiusX: 12.0,
                            radiusY: 12.0,
                        };
                        unsafe {
                            self.brushes.surface_hover.SetOpacity(0.35);
                            canvas
                                .ctx
                                .FillRoundedRectangle(&hover_card, &self.brushes.surface_hover);
                            self.brushes.surface_hover.SetOpacity(1.0);
                        }
                    }
                    let body_text = if notif.body.trim().is_empty() {
                        "Bấm để mở ứng dụng"
                    } else {
                        notif.body.as_str()
                    };
                    unsafe {
                        self.draw_text(
                            canvas,
                            &notif.title,
                            TextFormatSlot::Title,
                            &text_primary,
                            UiRectDip {
                                left: p.left + 18.0,
                                top: p.top + 38.0,
                                right: p.left + p.width - 18.0,
                                bottom: p.top + 59.0,
                            },
                        );
                        self.draw_text(
                            canvas,
                            body_text,
                            TextFormatSlot::BodyLeft,
                            &text_secondary,
                            UiRectDip {
                                left: p.left + 18.0,
                                top: p.top + 60.0,
                                right: p.left + p.width - 18.0,
                                bottom: p.top + p.height - 10.0,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }
}
