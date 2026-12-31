use plugins::prelude::*;

const DEFAULT_ACTIONS: [u8; 9] = [0, 1, 2, 5, 3, 7, 6, 4, 8];
const DEFAULT_DANCE_TOP: [u8; 3] = [0, 1, 2];
const DEFAULT_DANCE_BOTTOM: [u8; 2] = [3, 4];
const DEFAULT_SIGNS: [u8; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Actions,
    DanceTop,
    DanceBottom,
    Signs,
}

#[plugin]
struct QuickAction {
    /// Keep the panel closed when entering a room.
    stay_closed: bool,
    /// Saved order of the 9 action buttons (Sentar..Pulgar).
    action_order: Vec<u8>,
    /// Saved order of the top dance row (Norm, Pogo, Parar).
    dance_top_order: Vec<u8>,
    /// Saved order of the bottom dance row (Rollie, Duck).
    dance_bottom_order: Vec<u8>,
    /// Saved order of the 18 sign buttons.
    sign_order: Vec<u8>,
    /// Whether live reorder mode is active.
    #[skip]
    editing_order: bool,
    /// First selected button while swapping in reorder mode.
    #[skip]
    selected_slot: Option<(Group, usize)>,
}

impl QuickAction {
    fn ensure_orders(&mut self) {
        if !is_permutation(&self.action_order, DEFAULT_ACTIONS.len()) {
            self.action_order = DEFAULT_ACTIONS.to_vec();
        }
        if !is_permutation(&self.dance_top_order, DEFAULT_DANCE_TOP.len()) {
            self.dance_top_order = DEFAULT_DANCE_TOP.to_vec();
        }
        if !is_permutation(&self.dance_bottom_order, DEFAULT_DANCE_BOTTOM.len()) {
            self.dance_bottom_order = DEFAULT_DANCE_BOTTOM.to_vec();
        }
        if !is_permutation(&self.sign_order, DEFAULT_SIGNS.len()) {
            self.sign_order = DEFAULT_SIGNS.to_vec();
        }
    }

    fn swap_or_select(&mut self, group: Group, pos: usize) {
        match self.selected_slot {
            Some((sel_group, sel_pos)) if sel_group == group => {
                self.order_mut(group).swap(sel_pos, pos);
                self.selected_slot = None;
            }
            _ => {
                self.selected_slot = Some((group, pos));
            }
        }
    }

    fn order_mut(&mut self, group: Group) -> &mut Vec<u8> {
        match group {
            Group::Actions => &mut self.action_order,
            Group::DanceTop => &mut self.dance_top_order,
            Group::DanceBottom => &mut self.dance_bottom_order,
            Group::Signs => &mut self.sign_order,
        }
    }

    fn handle_action_click(&mut self, pos: usize, id: u8) {
        if self.editing_order {
            self.swap_or_select(Group::Actions, pos);
            return;
        }
        match id {
            0 => Me.rest(Posture::Sit),
            1 => Me.rest(Posture::Stand),
            2 => Me.express(Expression::Wave),
            3 => Me.express(Expression::Kiss),
            4 => Me.express(Expression::SixSeven),
            5 => Me.express(Expression::Laugh),
            6 => Me.express(Expression::Sleep),
            7 => Me.express(Expression::Jump),
            8 => Me.express(Expression::ThumbUp),
            _ => {}
        }
    }

    fn handle_dance_top_click(&mut self, pos: usize, id: u8) {
        if self.editing_order {
            self.swap_or_select(Group::DanceTop, pos);
            return;
        }
        match id {
            0 => Me.dance(Dance::Normal),
            1 => Me.dance(Dance::PogoMogo),
            2 => Me.dance(Dance::Stop),
            _ => {}
        }
    }

    fn handle_dance_bottom_click(&mut self, pos: usize, id: u8) {
        if self.editing_order {
            self.swap_or_select(Group::DanceBottom, pos);
            return;
        }
        match id {
            3 => Me.dance(Dance::Rollie),
            4 => Me.dance(Dance::DuckFunk),
            _ => {}
        }
    }

    fn handle_sign_click(&mut self, pos: usize, id: u8) {
        if self.editing_order {
            self.swap_or_select(Group::Signs, pos);
            return;
        }
        let sign = match id {
            0 => Sign::One,
            1 => Sign::Two,
            2 => Sign::Three,
            3 => Sign::Four,
            4 => Sign::Five,
            5 => Sign::Six,
            6 => Sign::Seven,
            7 => Sign::Eight,
            8 => Sign::Nine,
            9 => Sign::Ten,
            10 => Sign::Zero,
            11 => Sign::Smile,
            12 => Sign::Skull,
            13 => Sign::Heart,
            14 => Sign::YellowCard,
            15 => Sign::RedCard,
            16 => Sign::Football,
            17 => Sign::Exclamation,
            _ => return,
        };
        Me.hold_sign(sign);
    }

    fn draw_action_button(&mut self, ui: &mut Ui, pos: usize, id: u8) {
        let (img, tip) = match id {
            0 => (image!("btn_sit.png"), "Sit"),
            1 => (image!("btn_stand.png"), "Stand"),
            2 => (image!("btn_wave.png"), "Wave"),
            3 => (image!("btn_kiss.png"), "Kiss (HC/VIP)"),
            4 => (image!("btn_sixseven.png"), "67 (HC/VIP)"),
            5 => (image!("btn_laugh.png"), "Laugh (HC/VIP)"),
            6 => (image!("btn_idle.png"), "Idle (ZzZ)"),
            7 => (image!("btn_jump.png"), "Jump (HC/VIP)"),
            8 => (image!("btn_thumbs.png"), "Thumbs Up"),
            _ => return,
        };
        if ui.image(img).tip(tip).clicked() {
            self.handle_action_click(pos, id);
        }
    }

    fn draw_dance_top_button(&mut self, ui: &mut Ui, pos: usize, id: u8) {
        let (img, tip) = match id {
            0 => (image!("dance_normal.png"), "Normal"),
            1 => (image!("dance_pogo.png"), "Pogo Mogo (HC)"),
            2 => (image!("dance_stop.png"), "Stop dance"),
            _ => return,
        };
        if ui.image(img).tip(tip).clicked() {
            self.handle_dance_top_click(pos, id);
        }
    }

    fn draw_dance_bottom_button(&mut self, ui: &mut Ui, pos: usize, id: u8) {
        let (img, tip) = match id {
            3 => (image!("dance_rollie.png"), "Rollie (HC)"),
            4 => (image!("dance_duck.png"), "Duck Funk (HC)"),
            _ => return,
        };
        if ui.image(img).tip(tip).clicked() {
            self.handle_dance_bottom_click(pos, id);
        }
    }

    fn draw_sign_button(&mut self, ui: &mut Ui, pos: usize, id: u8) {
        let (img, tip) = match id {
            0 => (image!("sign_1.png"), "1"),
            1 => (image!("sign_2.png"), "2"),
            2 => (image!("sign_3.png"), "3"),
            3 => (image!("sign_4.png"), "4"),
            4 => (image!("sign_5.png"), "5"),
            5 => (image!("sign_6.png"), "6"),
            6 => (image!("sign_7.png"), "7"),
            7 => (image!("sign_8.png"), "8"),
            8 => (image!("sign_9.png"), "9"),
            9 => (image!("sign_10.png"), "10"),
            10 => (image!("sign_0.png"), "0"),
            11 => (image!("sign_smile.png"), ":)"),
            12 => (image!("sign_skull.png"), "Skull"),
            13 => (image!("sign_heart.png"), "Heart"),
            14 => (image!("sign_yellow.png"), "Yellow Card"),
            15 => (image!("sign_red.png"), "Red Card"),
            16 => (image!("sign_ball.png"), "Football"),
            17 => (image!("sign_excl.png"), "!"),
            _ => return,
        };
        if ui.image(img).tip(tip).clicked() {
            self.handle_sign_click(pos, id);
        }
    }
}

#[actions]
impl QuickAction {
    /// Opens or closes the Quick panel.
    #[window("Quick", width = 180)]
    #[command("qa")]
    #[toolbar("icon.png", "Quick")]
    fn show_panel(&mut self, ui: &mut Ui) {
        self.ensure_orders();

        // Top pencil edit bar: click once to enter reorder mode, again to confirm.
        let (edit_img, edit_tip) = if self.editing_order {
            (image!("btn_edit_on.png"), "Confirm order")
        } else {
            (image!("btn_edit.png"), "Edit order")
        };
        if ui.image(edit_img).tip(edit_tip).clicked() {
            self.editing_order = !self.editing_order;
            self.selected_slot = None;
        }

        // Actions column (Thumbs Up sits right below 67 by default).
        let actions = self.action_order.clone();
        for (pos, id) in actions.into_iter().enumerate() {
            self.draw_action_button(ui, pos, id);
        }

        ui.separator();

        // Bailes section header above the 3+2 dance rows.
        ui.image(image!("lbl_dances.png")).tip("Dances");

        let dance_top = self.dance_top_order.clone();
        ui.row(|ui| {
            for (pos, id) in dance_top.into_iter().enumerate() {
                self.draw_dance_top_button(ui, pos, id);
            }
        });

        let dance_bottom = self.dance_bottom_order.clone();
        ui.row(|ui| {
            for (pos, id) in dance_bottom.into_iter().enumerate() {
                self.draw_dance_bottom_button(ui, pos, id);
            }
        });

        ui.separator();

        // Signs 2x9 grid.
        let signs = self.sign_order.clone();
        for pair in signs.chunks(2).enumerate() {
            let (row_idx, chunk) = pair;
            ui.row(|ui| {
                for (offset, &id) in chunk.iter().enumerate() {
                    self.draw_sign_button(ui, row_idx * 2 + offset, id);
                }
            });
        }

        ui.toggle("Keep closed on room enter", &mut self.stay_closed);
    }
}

fn is_permutation(list: &[u8], len: usize) -> bool {
    if list.len() != len {
        return false;
    }
    let mut seen = vec![false; len];
    for &id in list {
        let idx = id as usize;
        if idx >= len || seen[idx] {
            return false;
        }
        seen[idx] = true;
    }
    true
}

#[cfg(test)]
mod tests {
    use plugins::testing::Client;
    use super::*;

    #[test]
    fn default_order_places_thumbs_up_below_sixseven() {
        let mut plugin = QuickAction::default();
        plugin.ensure_orders();
        assert_eq!(plugin.action_order[7], 4); // 67
        assert_eq!(plugin.action_order[8], 8); // Thumbs Up
    }

    #[test]
    fn permutation_validator_rejects_duplicates() {
        assert!(is_permutation(&DEFAULT_ACTIONS, DEFAULT_ACTIONS.len()));
        assert!(!is_permutation(&[0, 0, 1, 2, 3, 4, 5, 6, 7], 9));
        assert!(!is_permutation(&[0, 1, 2], 9));
    }

    #[test]
    fn reorder_swaps_two_slots_in_same_group() {
        let mut qa = QuickAction::default();
        qa.ensure_orders();
        qa.editing_order = true;
        qa.handle_action_click(0, 0);
        qa.handle_action_click(8, 8);
        assert_eq!(qa.action_order[0], 8);
        assert_eq!(qa.action_order[8], 0);
        assert!(qa.selected_slot.is_none());
    }
}
