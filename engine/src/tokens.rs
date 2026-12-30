//! Fast path for TeX's token-list scanner (tex.web, get_next).
use crate::tex::{Tex, ACTIVE_BASE, CAR_RET, LEFT_BRACE, OUTER_CALL, OUT_PARAM, RIGHT_BRACE, TAB_MARK, TOKEN_LIST};

impl Tex {
    /// Read an ordinary stored token without entering the full scanner. Leave
    /// the cursor untouched on fallback, including alignment and outer checks.
    #[inline]
    pub fn get_next(&mut self) {
        if self.cur_input.state_field != TOKEN_LIST || self.cur_input.loc_field == 0 {
            return self.get_next_full();
        }
        let entry = self.mem[self.cur_input.loc_field as usize];
        let token = entry.lh();
        // WEB's cs_token_flag, immediately below the control sequence range.
        const CS_TOKEN_FLAG: i32 = 4095;
        let (cs, cmd, chr) = if token >= CS_TOKEN_FLAG {
            let cs = token - CS_TOKEN_FLAG;
            let meaning = self.eqtb[(cs - ACTIVE_BASE) as usize];
            if meaning.b0() >= OUTER_CALL {
                return self.get_next_full();
            }
            (cs, meaning.b0(), meaning.rh())
        } else {
            let cmd = token / 256;
            match cmd {
                OUT_PARAM => return self.get_next_full(),
                LEFT_BRACE => self.align_state += 1,
                RIGHT_BRACE => self.align_state -= 1,
                _ => {}
            }
            (0, cmd, token % 256)
        };
        if (TAB_MARK..=CAR_RET).contains(&cmd) && self.align_state == 0 {
            return self.get_next_full();
        }
        self.cur_input.loc_field = entry.rh();
        self.cur_cs = cs;
        self.cur_cmd = cmd;
        self.cur_chr = chr;
    }
}
