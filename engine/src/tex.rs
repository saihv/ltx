// Knuth's TeX, translated from WEB by translate.py. Do not edit: change the
// change file, or the translator, and run it again.
#![allow(unused_mut, unused_variables, unused_assignments, unused_labels, unused_parens, unused_braces)]
#![allow(unreachable_code, dead_code, clippy::all)]
use crate::host::*;

pub const ETEX_VERSION: i32 = 2;
pub const TEXXET_CODE: i32 = 0;
pub const ETEX_STATES: i32 = 1;
pub const START_OF_TEX: i32 = 1;
pub const END_OF_TEX: i32 = 9998;
pub const FINAL_END: i32 = 9999;
pub const FONT_BASE: i32 = 0;
pub const HASH_SIZE: i32 = 262144;
pub const HASH_PRIME: i32 = 222823;
pub const HYPH_SIZE: i32 = 307;
pub const EXIT: i32 = 10;
pub const RESTART: i32 = 20;
pub const RESWITCH: i32 = 21;
pub const CONTINUE: i32 = 22;
pub const DONE: i32 = 30;
pub const DONE1: i32 = 31;
pub const DONE2: i32 = 32;
pub const DONE3: i32 = 33;
pub const DONE4: i32 = 34;
pub const DONE5: i32 = 35;
pub const DONE6: i32 = 36;
pub const FOUND: i32 = 40;
pub const FOUND1: i32 = 41;
pub const FOUND2: i32 = 42;
pub const NOT_FOUND: i32 = 45;
pub const NOT_FOUND1: i32 = 46;
pub const NOT_FOUND2: i32 = 47;
pub const NOT_FOUND3: i32 = 48;
pub const NOT_FOUND4: i32 = 49;
pub const COMMON_ENDING: i32 = 50;
pub const EMPTY: i32 = 0;
pub const FIRST_TEXT_CHAR: i32 = 0;
pub const LAST_TEXT_CHAR: i32 = 255;
pub const NULL_CODE: i32 = 0;
pub const CARRIAGE_RETURN: i32 = 13;
pub const INVALID_CODE: i32 = 127;
pub const NO_PRINT: i32 = 16;
pub const TERM_ONLY: i32 = 17;
pub const LOG_ONLY: i32 = 18;
pub const TERM_AND_LOG: i32 = 19;
pub const PSEUDO: i32 = 20;
pub const NEW_STRING: i32 = 21;
pub const MAX_SELECTOR: i32 = 21;
pub const BATCH_MODE: i32 = 0;
pub const NONSTOP_MODE: i32 = 1;
pub const SCROLL_MODE: i32 = 2;
pub const ERROR_STOP_MODE: i32 = 3;
pub const SPOTLESS: i32 = 0;
pub const WARNING_ISSUED: i32 = 1;
pub const ERROR_MESSAGE_ISSUED: i32 = 2;
pub const FATAL_ERROR_STOP: i32 = 3;
pub const INF_BAD: i32 = 10000;
pub const MIN_QUARTERWORD: i32 = 0;
pub const MAX_QUARTERWORD: i32 = 255;
pub const HLIST_NODE: i32 = 0;
pub const BOX_NODE_SIZE: i32 = 7;
pub const WIDTH_OFFSET: i32 = 1;
pub const DEPTH_OFFSET: i32 = 2;
pub const HEIGHT_OFFSET: i32 = 3;
pub const LIST_OFFSET: i32 = 5;
pub const NORMAL: i32 = 0;
pub const STRETCHING: i32 = 1;
pub const SHRINKING: i32 = 2;
pub const GLUE_OFFSET: i32 = 6;
pub const VLIST_NODE: i32 = 1;
pub const RULE_NODE: i32 = 2;
pub const RULE_NODE_SIZE: i32 = 4;
pub const INS_NODE: i32 = 3;
pub const INS_NODE_SIZE: i32 = 5;
pub const MARK_NODE: i32 = 4;
pub const SMALL_NODE_SIZE: i32 = 2;
pub const ADJUST_NODE: i32 = 5;
pub const LIGATURE_NODE: i32 = 6;
pub const DISC_NODE: i32 = 7;
pub const WHATSIT_NODE: i32 = 8;
pub const MATH_NODE: i32 = 9;
pub const BEFORE: i32 = 0;
pub const AFTER: i32 = 1;
pub const M_CODE: i32 = 2;
pub const BEGIN_M_CODE: i32 = M_CODE + BEFORE;
pub const END_M_CODE: i32 = M_CODE + AFTER;
pub const L_CODE: i32 = 4;
pub const BEGIN_L_CODE: i32 = L_CODE + BEGIN_M_CODE;
pub const END_L_CODE: i32 = L_CODE + END_M_CODE;
pub const R_CODE: i32 = L_CODE + L_CODE;
pub const BEGIN_R_CODE: i32 = R_CODE + BEGIN_M_CODE;
pub const END_R_CODE: i32 = R_CODE + END_M_CODE;
pub const GLUE_NODE: i32 = 10;
pub const COND_MATH_GLUE: i32 = 98;
pub const MU_GLUE: i32 = 99;
pub const A_LEADERS: i32 = 100;
pub const C_LEADERS: i32 = 101;
pub const X_LEADERS: i32 = 102;
pub const GLUE_SPEC_SIZE: i32 = 4;
pub const FIL: i32 = 1;
pub const FILL: i32 = 2;
pub const FILLL: i32 = 3;
pub const KERN_NODE: i32 = 11;
pub const EXPLICIT: i32 = 1;
pub const ACC_KERN: i32 = 2;
pub const LEFT_MARGIN: i32 = 3;
pub const RIGHT_MARGIN: i32 = 4;
pub const PENALTY_NODE: i32 = 12;
pub const INF_PENALTY: i32 = INF_BAD;
pub const EJECT_PENALTY: i32 = -INF_PENALTY;
pub const UNSET_NODE: i32 = 13;
pub const HI_MEM_STAT_USAGE: i32 = 14;
pub const ESCAPE: i32 = 0;
pub const RELAX: i32 = 0;
pub const LEFT_BRACE: i32 = 1;
pub const RIGHT_BRACE: i32 = 2;
pub const MATH_SHIFT: i32 = 3;
pub const TAB_MARK: i32 = 4;
pub const CAR_RET: i32 = 5;
pub const OUT_PARAM: i32 = 5;
pub const MAC_PARAM: i32 = 6;
pub const SUP_MARK: i32 = 7;
pub const SUB_MARK: i32 = 8;
pub const IGNORE: i32 = 9;
pub const ENDV: i32 = 9;
pub const SPACER: i32 = 10;
pub const LETTER: i32 = 11;
pub const OTHER_CHAR: i32 = 12;
pub const ACTIVE_CHAR: i32 = 13;
pub const PAR_END: i32 = 13;
pub const MATCH: i32 = 13;
pub const COMMENT: i32 = 14;
pub const END_MATCH: i32 = 14;
pub const STOP: i32 = 14;
pub const INVALID_CHAR: i32 = 15;
pub const DELIM_NUM: i32 = 15;
pub const MAX_CHAR_CODE: i32 = 15;
pub const CHAR_NUM: i32 = 16;
pub const MATH_CHAR_NUM: i32 = 17;
pub const MARK: i32 = 18;
pub const XRAY: i32 = 19;
pub const MAKE_BOX: i32 = 20;
pub const HMOVE: i32 = 21;
pub const VMOVE: i32 = 22;
pub const UN_HBOX: i32 = 23;
pub const UN_VBOX: i32 = 24;
pub const REMOVE_ITEM: i32 = 25;
pub const HSKIP: i32 = 26;
pub const VSKIP: i32 = 27;
pub const MSKIP: i32 = 28;
pub const KERN: i32 = 29;
pub const MKERN: i32 = 30;
pub const LEADER_SHIP: i32 = 31;
pub const HALIGN: i32 = 32;
pub const VALIGN: i32 = 33;
pub const NO_ALIGN: i32 = 34;
pub const VRULE: i32 = 35;
pub const HRULE: i32 = 36;
pub const INSERT: i32 = 37;
pub const VADJUST: i32 = 38;
pub const IGNORE_SPACES: i32 = 39;
pub const AFTER_ASSIGNMENT: i32 = 40;
pub const AFTER_GROUP: i32 = 41;
pub const BREAK_PENALTY: i32 = 42;
pub const START_PAR: i32 = 43;
pub const ITAL_CORR: i32 = 44;
pub const ACCENT: i32 = 45;
pub const MATH_ACCENT: i32 = 46;
pub const DISCRETIONARY: i32 = 47;
pub const EQ_NO: i32 = 48;
pub const LEFT_RIGHT: i32 = 49;
pub const MATH_COMP: i32 = 50;
pub const LIMIT_SWITCH: i32 = 51;
pub const ABOVE: i32 = 52;
pub const MATH_STYLE: i32 = 53;
pub const MATH_CHOICE: i32 = 54;
pub const NON_SCRIPT: i32 = 55;
pub const VCENTER: i32 = 56;
pub const CASE_SHIFT: i32 = 57;
pub const MESSAGE: i32 = 58;
pub const EXTENSION: i32 = 59;
pub const IN_STREAM: i32 = 60;
pub const BEGIN_GROUP: i32 = 61;
pub const END_GROUP: i32 = 62;
pub const OMIT: i32 = 63;
pub const EX_SPACE: i32 = 64;
pub const NO_BOUNDARY: i32 = 65;
pub const RADICAL: i32 = 66;
pub const END_CS_NAME: i32 = 67;
pub const MIN_INTERNAL: i32 = 68;
pub const CHAR_GIVEN: i32 = 68;
pub const MATH_GIVEN: i32 = 69;
pub const LAST_ITEM: i32 = 70;
pub const MAX_NON_PREFIXED_COMMAND: i32 = 70;
pub const TOKS_REGISTER: i32 = 71;
pub const ASSIGN_TOKS: i32 = 72;
pub const ASSIGN_INT: i32 = 73;
pub const ASSIGN_DIMEN: i32 = 74;
pub const ASSIGN_GLUE: i32 = 75;
pub const ASSIGN_MU_GLUE: i32 = 76;
pub const ASSIGN_FONT_DIMEN: i32 = 77;
pub const ASSIGN_FONT_INT: i32 = 78;
pub const SET_AUX: i32 = 79;
pub const SET_PREV_GRAF: i32 = 80;
pub const SET_PAGE_DIMEN: i32 = 81;
pub const SET_PAGE_INT: i32 = 82;
pub const SET_BOX_DIMEN: i32 = 83;
pub const SET_SHAPE: i32 = 84;
pub const DEF_CODE: i32 = 85;
pub const DEF_FAMILY: i32 = 86;
pub const SET_FONT: i32 = 87;
pub const DEF_FONT: i32 = 88;
pub const REGISTER: i32 = 89;
pub const MAX_INTERNAL: i32 = 89;
pub const ADVANCE: i32 = 90;
pub const MULTIPLY: i32 = 91;
pub const DIVIDE: i32 = 92;
pub const PREFIX: i32 = 93;
pub const LET: i32 = 94;
pub const SHORTHAND_DEF: i32 = 95;
pub const READ_TO_CS: i32 = 96;
pub const DEF: i32 = 97;
pub const SET_BOX: i32 = 98;
pub const HYPH_DATA: i32 = 99;
pub const SET_INTERACTION: i32 = 100;
pub const MAX_COMMAND: i32 = 100;
pub const UNDEFINED_CS: i32 = MAX_COMMAND + 1;
pub const EXPAND_AFTER: i32 = MAX_COMMAND + 2;
pub const NO_EXPAND: i32 = MAX_COMMAND + 3;
pub const INPUT: i32 = MAX_COMMAND + 4;
pub const IF_TEST: i32 = MAX_COMMAND + 5;
pub const FI_OR_ELSE: i32 = MAX_COMMAND + 6;
pub const CS_NAME: i32 = MAX_COMMAND + 7;
pub const CONVERT: i32 = MAX_COMMAND + 8;
pub const THE: i32 = MAX_COMMAND + 9;
pub const TOP_BOT_MARK: i32 = MAX_COMMAND + 10;
pub const CALL: i32 = MAX_COMMAND + 11;
pub const LONG_CALL: i32 = MAX_COMMAND + 12;
pub const OUTER_CALL: i32 = MAX_COMMAND + 13;
pub const LONG_OUTER_CALL: i32 = MAX_COMMAND + 14;
pub const END_TEMPLATE: i32 = MAX_COMMAND + 15;
pub const DONT_EXPAND: i32 = MAX_COMMAND + 16;
pub const GLUE_REF: i32 = MAX_COMMAND + 17;
pub const SHAPE_REF: i32 = MAX_COMMAND + 18;
pub const BOX_REF: i32 = MAX_COMMAND + 19;
pub const DATA: i32 = MAX_COMMAND + 20;
pub const VMODE: i32 = 1;
pub const HMODE: i32 = (VMODE + MAX_COMMAND) + 1;
pub const MMODE: i32 = (HMODE + MAX_COMMAND) + 1;
pub const LEVEL_ZERO: i32 = MIN_QUARTERWORD;
pub const LEVEL_ONE: i32 = LEVEL_ZERO + 1;
pub const ACTIVE_BASE: i32 = 1;
pub const SINGLE_BASE: i32 = ACTIVE_BASE + 256;
pub const NULL_CS: i32 = SINGLE_BASE + 256;
pub const HASH_BASE: i32 = NULL_CS + 1;
pub const FROZEN_CONTROL_SEQUENCE: i32 = HASH_BASE + HASH_SIZE;
pub const FROZEN_PROTECTION: i32 = FROZEN_CONTROL_SEQUENCE;
pub const FROZEN_CR: i32 = FROZEN_CONTROL_SEQUENCE + 1;
pub const FROZEN_END_GROUP: i32 = FROZEN_CONTROL_SEQUENCE + 2;
pub const FROZEN_RIGHT: i32 = FROZEN_CONTROL_SEQUENCE + 3;
pub const FROZEN_FI: i32 = FROZEN_CONTROL_SEQUENCE + 4;
pub const FROZEN_END_TEMPLATE: i32 = FROZEN_CONTROL_SEQUENCE + 5;
pub const FROZEN_ENDV: i32 = FROZEN_CONTROL_SEQUENCE + 6;
pub const FROZEN_RELAX: i32 = FROZEN_CONTROL_SEQUENCE + 7;
pub const END_WRITE: i32 = FROZEN_CONTROL_SEQUENCE + 8;
pub const FROZEN_DONT_EXPAND: i32 = FROZEN_CONTROL_SEQUENCE + 9;
pub const FROZEN_NULL_FONT: i32 = FROZEN_CONTROL_SEQUENCE + 10;
pub const FONT_ID_BASE: i32 = FROZEN_NULL_FONT - FONT_BASE;
pub const UNDEFINED_CONTROL_SEQUENCE: i32 = FROZEN_NULL_FONT + 257;
pub const GLUE_BASE: i32 = UNDEFINED_CONTROL_SEQUENCE + 1;
pub const LINE_SKIP_CODE: i32 = 0;
pub const BASELINE_SKIP_CODE: i32 = 1;
pub const PAR_SKIP_CODE: i32 = 2;
pub const ABOVE_DISPLAY_SKIP_CODE: i32 = 3;
pub const BELOW_DISPLAY_SKIP_CODE: i32 = 4;
pub const ABOVE_DISPLAY_SHORT_SKIP_CODE: i32 = 5;
pub const BELOW_DISPLAY_SHORT_SKIP_CODE: i32 = 6;
pub const LEFT_SKIP_CODE: i32 = 7;
pub const RIGHT_SKIP_CODE: i32 = 8;
pub const TOP_SKIP_CODE: i32 = 9;
pub const SPLIT_TOP_SKIP_CODE: i32 = 10;
pub const TAB_SKIP_CODE: i32 = 11;
pub const SPACE_SKIP_CODE: i32 = 12;
pub const XSPACE_SKIP_CODE: i32 = 13;
pub const PAR_FILL_SKIP_CODE: i32 = 14;
pub const THIN_MU_SKIP_CODE: i32 = 15;
pub const MED_MU_SKIP_CODE: i32 = 16;
pub const THICK_MU_SKIP_CODE: i32 = 17;
pub const GLUE_PARS: i32 = 18;
pub const SKIP_BASE: i32 = GLUE_BASE + GLUE_PARS;
pub const MU_SKIP_BASE: i32 = SKIP_BASE + 256;
pub const LOCAL_BASE: i32 = MU_SKIP_BASE + 256;
pub const PAR_SHAPE_LOC: i32 = LOCAL_BASE;
pub const OUTPUT_ROUTINE_LOC: i32 = LOCAL_BASE + 1;
pub const EVERY_PAR_LOC: i32 = LOCAL_BASE + 2;
pub const EVERY_MATH_LOC: i32 = LOCAL_BASE + 3;
pub const EVERY_DISPLAY_LOC: i32 = LOCAL_BASE + 4;
pub const EVERY_HBOX_LOC: i32 = LOCAL_BASE + 5;
pub const EVERY_VBOX_LOC: i32 = LOCAL_BASE + 6;
pub const EVERY_JOB_LOC: i32 = LOCAL_BASE + 7;
pub const EVERY_CR_LOC: i32 = LOCAL_BASE + 8;
pub const ERR_HELP_LOC: i32 = LOCAL_BASE + 9;
pub const TEX_TOKS: i32 = LOCAL_BASE + 10;
pub const ETEX_TOKS_BASE: i32 = TEX_TOKS;
pub const EVERY_EOF_LOC: i32 = ETEX_TOKS_BASE;
pub const LTX_BASE: i32 = 100;
pub const LTX_TOKS_BASE: i32 = ETEX_TOKS_BASE + 1;
pub const ETEX_TOKS: i32 = LTX_TOKS_BASE + 4;
pub const TOKS_BASE: i32 = ETEX_TOKS;
pub const ETEX_PEN_BASE: i32 = TOKS_BASE + 256;
pub const INTER_LINE_PENALTIES_LOC: i32 = ETEX_PEN_BASE;
pub const CLUB_PENALTIES_LOC: i32 = ETEX_PEN_BASE + 1;
pub const WIDOW_PENALTIES_LOC: i32 = ETEX_PEN_BASE + 2;
pub const DISPLAY_WIDOW_PENALTIES_LOC: i32 = ETEX_PEN_BASE + 3;
pub const ETEX_PENS: i32 = ETEX_PEN_BASE + 4;
pub const BOX_BASE: i32 = ETEX_PENS;
pub const CUR_FONT_LOC: i32 = BOX_BASE + 256;
pub const MATH_FONT_BASE: i32 = CUR_FONT_LOC + 1;
pub const CAT_CODE_BASE: i32 = MATH_FONT_BASE + 48;
pub const LC_CODE_BASE: i32 = CAT_CODE_BASE + 256;
pub const UC_CODE_BASE: i32 = LC_CODE_BASE + 256;
pub const SF_CODE_BASE: i32 = UC_CODE_BASE + 256;
pub const MATH_CODE_BASE: i32 = SF_CODE_BASE + 256;
pub const INT_BASE: i32 = MATH_CODE_BASE + 256;
pub const PRETOLERANCE_CODE: i32 = 0;
pub const TOLERANCE_CODE: i32 = 1;
pub const LINE_PENALTY_CODE: i32 = 2;
pub const HYPHEN_PENALTY_CODE: i32 = 3;
pub const EX_HYPHEN_PENALTY_CODE: i32 = 4;
pub const CLUB_PENALTY_CODE: i32 = 5;
pub const WIDOW_PENALTY_CODE: i32 = 6;
pub const DISPLAY_WIDOW_PENALTY_CODE: i32 = 7;
pub const BROKEN_PENALTY_CODE: i32 = 8;
pub const BIN_OP_PENALTY_CODE: i32 = 9;
pub const REL_PENALTY_CODE: i32 = 10;
pub const PRE_DISPLAY_PENALTY_CODE: i32 = 11;
pub const POST_DISPLAY_PENALTY_CODE: i32 = 12;
pub const INTER_LINE_PENALTY_CODE: i32 = 13;
pub const DOUBLE_HYPHEN_DEMERITS_CODE: i32 = 14;
pub const FINAL_HYPHEN_DEMERITS_CODE: i32 = 15;
pub const ADJ_DEMERITS_CODE: i32 = 16;
pub const MAG_CODE: i32 = 17;
pub const DELIMITER_FACTOR_CODE: i32 = 18;
pub const LOOSENESS_CODE: i32 = 19;
pub const TIME_CODE: i32 = 20;
pub const DAY_CODE: i32 = 21;
pub const MONTH_CODE: i32 = 22;
pub const YEAR_CODE: i32 = 23;
pub const SHOW_BOX_BREADTH_CODE: i32 = 24;
pub const SHOW_BOX_DEPTH_CODE: i32 = 25;
pub const HBADNESS_CODE: i32 = 26;
pub const VBADNESS_CODE: i32 = 27;
pub const PAUSING_CODE: i32 = 28;
pub const TRACING_ONLINE_CODE: i32 = 29;
pub const TRACING_MACROS_CODE: i32 = 30;
pub const TRACING_STATS_CODE: i32 = 31;
pub const TRACING_PARAGRAPHS_CODE: i32 = 32;
pub const TRACING_PAGES_CODE: i32 = 33;
pub const TRACING_OUTPUT_CODE: i32 = 34;
pub const TRACING_LOST_CHARS_CODE: i32 = 35;
pub const TRACING_COMMANDS_CODE: i32 = 36;
pub const TRACING_RESTORES_CODE: i32 = 37;
pub const UC_HYPH_CODE: i32 = 38;
pub const OUTPUT_PENALTY_CODE: i32 = 39;
pub const MAX_DEAD_CYCLES_CODE: i32 = 40;
pub const HANG_AFTER_CODE: i32 = 41;
pub const FLOATING_PENALTY_CODE: i32 = 42;
pub const GLOBAL_DEFS_CODE: i32 = 43;
pub const CUR_FAM_CODE: i32 = 44;
pub const ESCAPE_CHAR_CODE: i32 = 45;
pub const DEFAULT_HYPHEN_CHAR_CODE: i32 = 46;
pub const DEFAULT_SKEW_CHAR_CODE: i32 = 47;
pub const END_LINE_CHAR_CODE: i32 = 48;
pub const NEW_LINE_CHAR_CODE: i32 = 49;
pub const LANGUAGE_CODE: i32 = 50;
pub const LEFT_HYPHEN_MIN_CODE: i32 = 51;
pub const RIGHT_HYPHEN_MIN_CODE: i32 = 52;
pub const HOLDING_INSERTS_CODE: i32 = 53;
pub const ERROR_CONTEXT_LINES_CODE: i32 = 54;
pub const TEX_INT_PARS: i32 = 55;
pub const ETEX_INT_BASE: i32 = TEX_INT_PARS;
pub const TRACING_ASSIGNS_CODE: i32 = ETEX_INT_BASE;
pub const TRACING_GROUPS_CODE: i32 = ETEX_INT_BASE + 1;
pub const TRACING_IFS_CODE: i32 = ETEX_INT_BASE + 2;
pub const TRACING_SCAN_TOKENS_CODE: i32 = ETEX_INT_BASE + 3;
pub const TRACING_NESTING_CODE: i32 = ETEX_INT_BASE + 4;
pub const PRE_DISPLAY_DIRECTION_CODE: i32 = ETEX_INT_BASE + 5;
pub const LAST_LINE_FIT_CODE: i32 = ETEX_INT_BASE + 6;
pub const SAVING_VDISCARDS_CODE: i32 = ETEX_INT_BASE + 7;
pub const SAVING_HYPH_CODES_CODE: i32 = ETEX_INT_BASE + 8;
pub const ETEX_STATE_CODE: i32 = ETEX_INT_BASE + 9;
pub const ETEX_INT_PARS: i32 = ETEX_STATE_CODE + ETEX_STATES;
pub const LTX_INT_PARS: i32 = ETEX_INT_PARS;
pub const INT_PARS: i32 = LTX_INT_PARS + 48;
pub const COUNT_BASE: i32 = INT_BASE + INT_PARS;
pub const DEL_CODE_BASE: i32 = COUNT_BASE + 256;
pub const DIMEN_BASE: i32 = DEL_CODE_BASE + 256;
pub const PAR_INDENT_CODE: i32 = 0;
pub const MATH_SURROUND_CODE: i32 = 1;
pub const LINE_SKIP_LIMIT_CODE: i32 = 2;
pub const HSIZE_CODE: i32 = 3;
pub const VSIZE_CODE: i32 = 4;
pub const MAX_DEPTH_CODE: i32 = 5;
pub const SPLIT_MAX_DEPTH_CODE: i32 = 6;
pub const BOX_MAX_DEPTH_CODE: i32 = 7;
pub const HFUZZ_CODE: i32 = 8;
pub const VFUZZ_CODE: i32 = 9;
pub const DELIMITER_SHORTFALL_CODE: i32 = 10;
pub const NULL_DELIMITER_SPACE_CODE: i32 = 11;
pub const SCRIPT_SPACE_CODE: i32 = 12;
pub const PRE_DISPLAY_SIZE_CODE: i32 = 13;
pub const DISPLAY_WIDTH_CODE: i32 = 14;
pub const DISPLAY_INDENT_CODE: i32 = 15;
pub const OVERFULL_RULE_CODE: i32 = 16;
pub const HANG_INDENT_CODE: i32 = 17;
pub const H_OFFSET_CODE: i32 = 18;
pub const V_OFFSET_CODE: i32 = 19;
pub const EMERGENCY_STRETCH_CODE: i32 = 20;
pub const LTX_DIMEN_PARS: i32 = 21;
pub const DIMEN_PARS: i32 = LTX_DIMEN_PARS + 16;
pub const SCALED_BASE: i32 = DIMEN_BASE + DIMEN_PARS;
pub const EQTB_SIZE: i32 = SCALED_BASE + 255;
pub const RESTORE_OLD_VALUE: i32 = 0;
pub const RESTORE_ZERO: i32 = 1;
pub const INSERT_TOKEN: i32 = 2;
pub const LEVEL_BOUNDARY: i32 = 3;
pub const RESTORE_SA: i32 = 4;
pub const BOTTOM_LEVEL: i32 = 0;
pub const SIMPLE_GROUP: i32 = 1;
pub const HBOX_GROUP: i32 = 2;
pub const ADJUSTED_HBOX_GROUP: i32 = 3;
pub const VBOX_GROUP: i32 = 4;
pub const VTOP_GROUP: i32 = 5;
pub const ALIGN_GROUP: i32 = 6;
pub const NO_ALIGN_GROUP: i32 = 7;
pub const OUTPUT_GROUP: i32 = 8;
pub const MATH_GROUP: i32 = 9;
pub const DISC_GROUP: i32 = 10;
pub const INSERT_GROUP: i32 = 11;
pub const VCENTER_GROUP: i32 = 12;
pub const MATH_CHOICE_GROUP: i32 = 13;
pub const SEMI_SIMPLE_GROUP: i32 = 14;
pub const MATH_SHIFT_GROUP: i32 = 15;
pub const MATH_LEFT_GROUP: i32 = 16;
pub const MAX_GROUP_CODE: i32 = 16;
pub const LEFT_BRACE_TOKEN: i32 = 256;
pub const LEFT_BRACE_LIMIT: i32 = 512;
pub const RIGHT_BRACE_TOKEN: i32 = 512;
pub const RIGHT_BRACE_LIMIT: i32 = 768;
pub const MATH_SHIFT_TOKEN: i32 = 768;
pub const TAB_TOKEN: i32 = 1024;
pub const OUT_PARAM_TOKEN: i32 = 1280;
pub const SPACE_TOKEN: i32 = 2592;
pub const LETTER_TOKEN: i32 = 2816;
pub const OTHER_TOKEN: i32 = 3072;
pub const MATCH_TOKEN: i32 = 3328;
pub const END_MATCH_TOKEN: i32 = 3584;
pub const PROTECTED_TOKEN: i32 = 3585;
pub const MID_LINE: i32 = 1;
pub const SKIP_BLANKS: i32 = 2 + MAX_CHAR_CODE;
pub const NEW_LINE: i32 = (3 + MAX_CHAR_CODE) + MAX_CHAR_CODE;
pub const SKIPPING: i32 = 1;
pub const DEFINING: i32 = 2;
pub const MATCHING: i32 = 3;
pub const ALIGNING: i32 = 4;
pub const ABSORBING: i32 = 5;
pub const TOKEN_LIST: i32 = 0;
pub const PARAMETER: i32 = 0;
pub const U_TEMPLATE: i32 = 1;
pub const V_TEMPLATE: i32 = 2;
pub const BACKED_UP: i32 = 3;
pub const INSERTED: i32 = 4;
pub const MACRO: i32 = 5;
pub const OUTPUT_TEXT: i32 = 6;
pub const EVERY_PAR_TEXT: i32 = 7;
pub const EVERY_MATH_TEXT: i32 = 8;
pub const EVERY_DISPLAY_TEXT: i32 = 9;
pub const EVERY_HBOX_TEXT: i32 = 10;
pub const EVERY_VBOX_TEXT: i32 = 11;
pub const EVERY_JOB_TEXT: i32 = 12;
pub const EVERY_CR_TEXT: i32 = 13;
pub const MARK_TEXT: i32 = 14;
pub const ETEX_TEXT_OFFSET: i32 = OUTPUT_ROUTINE_LOC - OUTPUT_TEXT;
pub const EVERY_EOF_TEXT: i32 = EVERY_EOF_LOC - ETEX_TEXT_OFFSET;
pub const WRITE_TEXT: i32 = TOKS_BASE - ETEX_TEXT_OFFSET;
pub const SWITCH: i32 = 25;
pub const START_CS: i32 = 26;
pub const NO_EXPAND_FLAG: i32 = 257;
pub const TOP_MARK_CODE: i32 = 0;
pub const FIRST_MARK_CODE: i32 = 1;
pub const BOT_MARK_CODE: i32 = 2;
pub const SPLIT_FIRST_MARK_CODE: i32 = 3;
pub const SPLIT_BOT_MARK_CODE: i32 = 4;
pub const INT_VAL: i32 = 0;
pub const DIMEN_VAL: i32 = 1;
pub const GLUE_VAL: i32 = 2;
pub const MU_VAL: i32 = 3;
pub const IDENT_VAL: i32 = 4;
pub const TOK_VAL: i32 = 5;
pub const LAST_NODE_TYPE_CODE: i32 = GLUE_VAL + 1;
pub const INPUT_LINE_NO_CODE: i32 = GLUE_VAL + 2;
pub const BADNESS_CODE: i32 = INPUT_LINE_NO_CODE + 1;
pub const ETEX_INT: i32 = BADNESS_CODE + 1;
pub const ETEX_DIM: i32 = ETEX_INT + 8;
pub const ETEX_GLUE: i32 = ETEX_DIM + 9;
pub const ETEX_MU: i32 = ETEX_GLUE + 1;
pub const ETEX_EXPR: i32 = ETEX_MU + 1;
pub const OCTAL_TOKEN: i32 = OTHER_TOKEN + 39;
pub const HEX_TOKEN: i32 = OTHER_TOKEN + 34;
pub const ALPHA_TOKEN: i32 = OTHER_TOKEN + 96;
pub const POINT_TOKEN: i32 = OTHER_TOKEN + 46;
pub const CONTINENTAL_POINT_TOKEN: i32 = OTHER_TOKEN + 44;
pub const ZERO_TOKEN: i32 = OTHER_TOKEN + 48;
pub const A_TOKEN: i32 = LETTER_TOKEN + 65;
pub const OTHER_A_TOKEN: i32 = OTHER_TOKEN + 65;
pub const ATTACH_FRACTION: i32 = 88;
pub const ATTACH_SIGN: i32 = 89;
pub const DEFAULT_RULE: i32 = 26214;
pub const NUMBER_CODE: i32 = 0;
pub const ROMAN_NUMERAL_CODE: i32 = 1;
pub const STRING_CODE: i32 = 2;
pub const MEANING_CODE: i32 = 3;
pub const FONT_NAME_CODE: i32 = 4;
pub const ETEX_CONVERT_BASE: i32 = 5;
pub const ETEX_REVISION_CODE: i32 = ETEX_CONVERT_BASE;
pub const ETEX_CONVERT_CODES: i32 = ETEX_CONVERT_BASE + 1;
pub const JOB_NAME_CODE: i32 = ETEX_CONVERT_CODES;
pub const CLOSED: i32 = 2;
pub const JUST_OPEN: i32 = 1;
pub const UNLESS_CODE: i32 = 32;
pub const IF_CHAR_CODE: i32 = 0;
pub const IF_CAT_CODE: i32 = 1;
pub const IF_INT_CODE: i32 = 2;
pub const IF_DIM_CODE: i32 = 3;
pub const IF_ODD_CODE: i32 = 4;
pub const IF_VMODE_CODE: i32 = 5;
pub const IF_HMODE_CODE: i32 = 6;
pub const IF_MMODE_CODE: i32 = 7;
pub const IF_INNER_CODE: i32 = 8;
pub const IF_VOID_CODE: i32 = 9;
pub const IF_HBOX_CODE: i32 = 10;
pub const IF_VBOX_CODE: i32 = 11;
pub const IFX_CODE: i32 = 12;
pub const IF_EOF_CODE: i32 = 13;
pub const IF_TRUE_CODE: i32 = 14;
pub const IF_FALSE_CODE: i32 = 15;
pub const IF_CASE_CODE: i32 = 16;
pub const IF_NODE_SIZE: i32 = 2;
pub const IF_CODE: i32 = 1;
pub const FI_CODE: i32 = 2;
pub const ELSE_CODE: i32 = 3;
pub const OR_CODE: i32 = 4;
pub const FORMAT_DEFAULT_LENGTH: i32 = 20;
pub const FORMAT_AREA_LENGTH: i32 = 11;
pub const FORMAT_EXT_LENGTH: i32 = 4;
pub const FORMAT_EXTENSION: i32 = 797;
pub const NO_TAG: i32 = 0;
pub const LIG_TAG: i32 = 1;
pub const LIST_TAG: i32 = 2;
pub const EXT_TAG: i32 = 3;
pub const SLANT_CODE: i32 = 1;
pub const SPACE_CODE: i32 = 2;
pub const SPACE_STRETCH_CODE: i32 = 3;
pub const SPACE_SHRINK_CODE: i32 = 4;
pub const X_HEIGHT_CODE: i32 = 5;
pub const QUAD_CODE: i32 = 6;
pub const EXTRA_SPACE_CODE: i32 = 7;
pub const NON_ADDRESS: i32 = 0;
pub const BAD_TFM: i32 = 11;
pub const SET_CHAR_0: i32 = 0;
pub const SET1: i32 = 128;
pub const SET_RULE: i32 = 132;
pub const PUT_RULE: i32 = 137;
pub const NOP: i32 = 138;
pub const BOP: i32 = 139;
pub const EOP: i32 = 140;
pub const PUSH: i32 = 141;
pub const POP: i32 = 142;
pub const RIGHT1: i32 = 143;
pub const W0: i32 = 147;
pub const W1: i32 = 148;
pub const X0: i32 = 152;
pub const X1: i32 = 153;
pub const DOWN1: i32 = 157;
pub const Y0: i32 = 161;
pub const Y1: i32 = 162;
pub const Z0: i32 = 166;
pub const Z1: i32 = 167;
pub const FNT_NUM_0: i32 = 171;
pub const FNT1: i32 = 235;
pub const XXX1: i32 = 239;
pub const XXX4: i32 = 242;
pub const FNT_DEF1: i32 = 243;
pub const PRE: i32 = 247;
pub const POST: i32 = 248;
pub const POST_POST: i32 = 249;
pub const ID_BYTE: i32 = 2;
pub const MOVEMENT_NODE_SIZE: i32 = 3;
pub const Y_HERE: i32 = 1;
pub const Z_HERE: i32 = 2;
pub const YZ_OK: i32 = 3;
pub const Y_OK: i32 = 4;
pub const Z_OK: i32 = 5;
pub const D_FIXED: i32 = 6;
pub const NONE_SEEN: i32 = 0;
pub const Y_SEEN: i32 = 6;
pub const Z_SEEN: i32 = 12;
pub const REVERSED: i32 = 1;
pub const DLIST: i32 = 2;
pub const LEFT_TO_RIGHT: i32 = 0;
pub const RIGHT_TO_LEFT: i32 = 1;
pub const MOVE_PAST: i32 = 13;
pub const FIN_RULE: i32 = 14;
pub const NEXT_P: i32 = 15;
pub const EXACTLY: i32 = 0;
pub const ADDITIONAL: i32 = 1;
pub const NOAD_SIZE: i32 = 4;
pub const MATH_CHAR: i32 = 1;
pub const SUB_BOX: i32 = 2;
pub const SUB_MLIST: i32 = 3;
pub const MATH_TEXT_CHAR: i32 = 4;
pub const ORD_NOAD: i32 = UNSET_NODE + 3;
pub const OP_NOAD: i32 = ORD_NOAD + 1;
pub const BIN_NOAD: i32 = ORD_NOAD + 2;
pub const REL_NOAD: i32 = ORD_NOAD + 3;
pub const OPEN_NOAD: i32 = ORD_NOAD + 4;
pub const CLOSE_NOAD: i32 = ORD_NOAD + 5;
pub const PUNCT_NOAD: i32 = ORD_NOAD + 6;
pub const INNER_NOAD: i32 = ORD_NOAD + 7;
pub const LIMITS: i32 = 1;
pub const NO_LIMITS: i32 = 2;
pub const RADICAL_NOAD: i32 = INNER_NOAD + 1;
pub const RADICAL_NOAD_SIZE: i32 = 5;
pub const FRACTION_NOAD: i32 = RADICAL_NOAD + 1;
pub const FRACTION_NOAD_SIZE: i32 = 6;
pub const UNDER_NOAD: i32 = FRACTION_NOAD + 1;
pub const OVER_NOAD: i32 = UNDER_NOAD + 1;
pub const ACCENT_NOAD: i32 = OVER_NOAD + 1;
pub const ACCENT_NOAD_SIZE: i32 = 5;
pub const VCENTER_NOAD: i32 = ACCENT_NOAD + 1;
pub const LEFT_NOAD: i32 = VCENTER_NOAD + 1;
pub const RIGHT_NOAD: i32 = LEFT_NOAD + 1;
pub const STYLE_NODE: i32 = UNSET_NODE + 1;
pub const STYLE_NODE_SIZE: i32 = 3;
pub const DISPLAY_STYLE: i32 = 0;
pub const TEXT_STYLE: i32 = 2;
pub const SCRIPT_STYLE: i32 = 4;
pub const SCRIPT_SCRIPT_STYLE: i32 = 6;
pub const CRAMPED: i32 = 1;
pub const CHOICE_NODE: i32 = UNSET_NODE + 2;
pub const TEXT_SIZE: i32 = 0;
pub const SCRIPT_SIZE: i32 = 16;
pub const SCRIPT_SCRIPT_SIZE: i32 = 32;
pub const TOTAL_MATHSY_PARAMS: i32 = 22;
pub const TOTAL_MATHEX_PARAMS: i32 = 13;
pub const DONE_WITH_NOAD: i32 = 80;
pub const DONE_WITH_NODE: i32 = 81;
pub const CHECK_DIMENSIONS: i32 = 82;
pub const DELETE_Q: i32 = 83;
pub const MATH_SPACING: i32 = 904;
pub const ALIGN_STACK_NODE_SIZE: i32 = 5;
pub const SPAN_CODE: i32 = 256;
pub const CR_CODE: i32 = 257;
pub const CR_CR_CODE: i32 = CR_CODE + 1;
pub const SPAN_NODE_SIZE: i32 = 2;
pub const TIGHT_FIT: i32 = 3;
pub const LOOSE_FIT: i32 = 1;
pub const VERY_LOOSE_FIT: i32 = 0;
pub const DECENT_FIT: i32 = 2;
pub const ACTIVE_NODE_SIZE_NORMAL: i32 = 3;
pub const UNHYPHENATED: i32 = 0;
pub const HYPHENATED: i32 = 1;
pub const PASSIVE_NODE_SIZE: i32 = 2;
pub const DELTA_NODE_SIZE: i32 = 9;
pub const DELTA_NODE: i32 = 2;
pub const DEACTIVATE: i32 = 60;
pub const UPDATE_HEIGHTS: i32 = 90;
pub const INSERTS_ONLY: i32 = 1;
pub const BOX_THERE: i32 = 2;
pub const PAGE_INS_NODE_SIZE: i32 = 4;
pub const INSERTING: i32 = 0;
pub const SPLIT_UP: i32 = 1;
pub const CONTRIBUTE: i32 = 80;
pub const BIG_SWITCH: i32 = 60;
pub const MAIN_LOOP: i32 = 70;
pub const MAIN_LOOP_WRAPUP: i32 = 80;
pub const MAIN_LOOP_MOVE: i32 = 90;
pub const MAIN_LOOP_MOVE_LIG: i32 = 95;
pub const MAIN_LOOP_LOOKAHEAD: i32 = 100;
pub const MAIN_LIG_LOOP: i32 = 110;
pub const APPEND_NORMAL_SPACE: i32 = 120;
pub const FIL_CODE: i32 = 0;
pub const FILL_CODE: i32 = 1;
pub const SS_CODE: i32 = 2;
pub const FIL_NEG_CODE: i32 = 3;
pub const SKIP_CODE: i32 = 4;
pub const MSKIP_CODE: i32 = 5;
pub const BOX_CODE: i32 = 0;
pub const COPY_CODE: i32 = 1;
pub const LAST_BOX_CODE: i32 = 2;
pub const VSPLIT_CODE: i32 = 3;
pub const VTOP_CODE: i32 = 4;
pub const ABOVE_CODE: i32 = 0;
pub const OVER_CODE: i32 = 1;
pub const ATOP_CODE: i32 = 2;
pub const DELIMITED_CODE: i32 = 3;
pub const CHAR_DEF_CODE: i32 = 0;
pub const MATH_CHAR_DEF_CODE: i32 = 1;
pub const COUNT_DEF_CODE: i32 = 2;
pub const DIMEN_DEF_CODE: i32 = 3;
pub const SKIP_DEF_CODE: i32 = 4;
pub const MU_SKIP_DEF_CODE: i32 = 5;
pub const TOKS_DEF_CODE: i32 = 6;
pub const SHOW_CODE: i32 = 0;
pub const SHOW_BOX_CODE: i32 = 1;
pub const SHOW_THE_CODE: i32 = 2;
pub const SHOW_LISTS_CODE: i32 = 3;
pub const BAD_FMT: i32 = 6666;
pub const BREAKPOINT: i32 = 888;
pub const WRITE_NODE_SIZE: i32 = 2;
pub const OPEN_NODE_SIZE: i32 = 3;
pub const LTX_NODE_SIZE: i32 = 5;
pub const OPEN_NODE: i32 = 0;
pub const WRITE_NODE: i32 = 1;
pub const CLOSE_NODE: i32 = 2;
pub const SPECIAL_NODE: i32 = 3;
pub const LANGUAGE_NODE: i32 = 4;
pub const IMMEDIATE_CODE: i32 = 4;
pub const SET_LANGUAGE_CODE: i32 = 5;
pub const ETEX_STATE_BASE: i32 = INT_BASE + ETEX_STATE_CODE;
pub const ETEX_VERSION_CODE: i32 = ETEX_INT;
pub const CURRENT_GROUP_LEVEL_CODE: i32 = ETEX_INT + 1;
pub const CURRENT_GROUP_TYPE_CODE: i32 = ETEX_INT + 2;
pub const CURRENT_IF_LEVEL_CODE: i32 = ETEX_INT + 3;
pub const CURRENT_IF_TYPE_CODE: i32 = ETEX_INT + 4;
pub const CURRENT_IF_BRANCH_CODE: i32 = ETEX_INT + 5;
pub const FONT_CHAR_WD_CODE: i32 = ETEX_DIM;
pub const FONT_CHAR_HT_CODE: i32 = ETEX_DIM + 1;
pub const FONT_CHAR_DP_CODE: i32 = ETEX_DIM + 2;
pub const FONT_CHAR_IC_CODE: i32 = ETEX_DIM + 3;
pub const PAR_SHAPE_LENGTH_CODE: i32 = ETEX_DIM + 4;
pub const PAR_SHAPE_INDENT_CODE: i32 = ETEX_DIM + 5;
pub const PAR_SHAPE_DIMEN_CODE: i32 = ETEX_DIM + 6;
pub const SHOW_GROUPS: i32 = 4;
pub const SHOW_TOKENS: i32 = 5;
pub const SHOW_IFS: i32 = 6;
pub const EDGE_NODE: i32 = STYLE_NODE;
pub const EDGE_NODE_SIZE: i32 = STYLE_NODE_SIZE;
pub const SEGMENT_NODE: i32 = STYLE_NODE;
pub const SEGMENT_NODE_SIZE: i32 = STYLE_NODE_SIZE;
pub const IF_DEF_CODE: i32 = 17;
pub const IF_CS_CODE: i32 = 18;
pub const IF_FONT_CHAR_CODE: i32 = 19;
pub const EXPR_NONE: i32 = 0;
pub const EXPR_ADD: i32 = 1;
pub const EXPR_SUB: i32 = 2;
pub const EXPR_MULT: i32 = 3;
pub const EXPR_DIV: i32 = 4;
pub const EXPR_SCALE: i32 = 5;
pub const EXPR_NODE_SIZE: i32 = 4;
pub const TOO_BIG: i32 = 88;
pub const GLUE_STRETCH_ORDER_CODE: i32 = ETEX_INT + 6;
pub const GLUE_SHRINK_ORDER_CODE: i32 = ETEX_INT + 7;
pub const GLUE_STRETCH_CODE: i32 = ETEX_DIM + 7;
pub const GLUE_SHRINK_CODE: i32 = ETEX_DIM + 8;
pub const MU_TO_GLUE_CODE: i32 = ETEX_GLUE;
pub const GLUE_TO_MU_CODE: i32 = ETEX_MU;
pub const MARK_VAL: i32 = 6;
pub const DIMEN_VAL_LIMIT: i32 = 32;
pub const MU_VAL_LIMIT: i32 = 64;
pub const BOX_VAL_LIMIT: i32 = 80;
pub const TOK_VAL_LIMIT: i32 = 96;
pub const INDEX_NODE_SIZE: i32 = 9;
pub const POINTER_NODE_SIZE: i32 = 2;
pub const WORD_NODE_SIZE: i32 = 3;
pub const MARK_CLASS_NODE_SIZE: i32 = 4;
pub const ACTIVE_NODE_SIZE_EXTENDED: i32 = 5;
pub const FILE_NAME_SIZE: i32 = 1000;

#[derive(Clone, Copy, Default)]
pub struct ListStateRecord {
pub mode_field: i32,
pub head_field: i32,
pub tail_field: i32,
pub etex_aux_field: i32,
pub pg_field: i32,
pub ml_field: i32,
pub aux_field: Word,
}

#[derive(Clone, Copy, Default)]
pub struct InStateRecord {
pub state_field: i32,
pub index_field: i32,
pub start_field: i32,
pub loc_field: i32,
pub limit_field: i32,
pub name_field: i32,
}

/// A TeX, running or at rest.
pub struct Tex {
pub host: Host,
pub extra: crate::primitives::Extra,
pub pdf: crate::pdf::Pdf,
/// Who takes checkpoints, if anyone does.
pub keeper: Option<Box<crate::session::Keeper>>,
pub size: Sizes,
pub bad: i32,
pub xord: Vec<u8>,
pub xchr: Vec<u8>,
pub name_of_file: Vec<u8>,
pub name_length: i32,
pub buffer: Vec<u8>,
pub first: i32,
pub last: i32,
pub max_buf_stack: i32,
pub str_pool: Vec<u8>,
pub str_start: Vec<i32>,
pub pool_ptr: i32,
pub str_ptr: i32,
pub init_pool_ptr: i32,
pub init_str_ptr: i32,
pub selector: i32,
pub dig: Vec<i32>,
pub tally: i32,
pub term_offset: i32,
pub file_offset: i32,
pub trick_buf: Vec<u8>,
pub trick_count: i32,
pub first_count: i32,
pub interaction: i32,
pub deletions_allowed: bool,
pub set_box_allowed: bool,
pub history: i32,
pub error_count: i32,
pub help_line: Vec<i32>,
pub help_ptr: i32,
pub use_err_help: bool,
pub interrupt: i32,
pub ok_to_interrupt: bool,
pub arith_error: bool,
pub remainder: i32,
pub temp_ptr: i32,
pub mem: Vec<Word>,
pub lo_mem_max: i32,
pub hi_mem_min: i32,
pub var_used: i32,
pub dyn_used: i32,
pub avail: i32,
pub mem_end: i32,
pub rover: i32,
pub font_in_short_display: i32,
pub depth_threshold: i32,
pub breadth_max: i32,
pub nest: Vec<ListStateRecord>,
pub nest_ptr: i32,
pub max_nest_stack: i32,
pub cur_list: ListStateRecord,
pub shown_mode: i32,
pub old_setting: i32,
pub sys_time: i32,
pub sys_day: i32,
pub sys_month: i32,
pub sys_year: i32,
pub eqtb: Vec<Word>,
pub xeq_level: Vec<i32>,
pub hash: Vec<Word>,
pub hash_used: i32,
pub no_new_control_sequence: bool,
pub cs_count: i32,
pub save_stack: Vec<Word>,
pub save_ptr: i32,
pub max_save_stack: i32,
pub cur_level: i32,
pub cur_group: i32,
pub cur_boundary: i32,
pub mag_set: i32,
pub cur_cmd: i32,
pub cur_chr: i32,
pub cur_cs: i32,
pub cur_tok: i32,
pub input_stack: Vec<InStateRecord>,
pub input_ptr: i32,
pub max_in_stack: i32,
pub cur_input: InStateRecord,
pub in_open: i32,
pub open_parens: i32,
pub line: i32,
pub line_stack: Vec<i32>,
pub scanner_status: i32,
pub warning_index: i32,
pub def_ref: i32,
pub param_stack: Vec<i32>,
pub param_ptr: i32,
pub max_param_stack: i32,
pub align_state: i32,
pub base_ptr: i32,
pub par_loc: i32,
pub par_token: i32,
pub force_eof: bool,
pub cur_mark: Vec<i32>,
pub long_state: i32,
pub pstack: Vec<i32>,
pub cur_val: i32,
pub expand_depth_count: i32,
pub ltx_on: bool,
pub open_links: i32,
pub at_rest: bool,
pub resuming: bool,
pub in_csname: i32,
pub cur_val_level: i32,
pub radix: i32,
pub cur_order: i32,
pub read_open: Vec<i32>,
pub cond_ptr: i32,
pub if_limit: i32,
pub cur_if: i32,
pub if_line: i32,
pub skip_line: i32,
pub cur_name: i32,
pub cur_area: i32,
pub cur_ext: i32,
pub area_delimiter: i32,
pub ext_delimiter: i32,
pub tex_format_default: Vec<u8>,
pub name_in_progress: bool,
pub job_name: i32,
pub log_opened: bool,
pub output_file_name: i32,
pub log_name: i32,
pub font_info: Vec<Word>,
pub fmem_ptr: i32,
pub font_ptr: i32,
pub font_check: Vec<Word>,
pub font_size: Vec<i32>,
pub font_dsize: Vec<i32>,
pub font_params: Vec<i32>,
pub font_name: Vec<i32>,
pub font_area: Vec<i32>,
pub font_bc: Vec<u8>,
pub font_ec: Vec<u8>,
pub font_glue: Vec<i32>,
pub font_used: Vec<bool>,
pub hyphen_char: Vec<i32>,
pub skew_char: Vec<i32>,
pub bchar_label: Vec<i32>,
pub font_bchar: Vec<i32>,
pub font_false_bchar: Vec<i32>,
pub char_base: Vec<i32>,
pub width_base: Vec<i32>,
pub height_base: Vec<i32>,
pub depth_base: Vec<i32>,
pub italic_base: Vec<i32>,
pub lig_kern_base: Vec<i32>,
pub kern_base: Vec<i32>,
pub exten_base: Vec<i32>,
pub param_base: Vec<i32>,
pub null_character: Word,
pub total_pages: i32,
pub max_v: i32,
pub max_h: i32,
pub max_push: i32,
pub last_bop: i32,
pub dead_cycles: i32,
pub doing_leaders: bool,
pub c: i32,
pub f: i32,
pub rule_ht: i32,
pub rule_dp: i32,
pub rule_wd: i32,
pub g: i32,
pub lq: i32,
pub lr: i32,
pub dvi_buf: Vec<u8>,
pub half_buf: i32,
pub dvi_limit: i32,
pub dvi_ptr: i32,
pub dvi_offset: i32,
pub dvi_gone: i32,
pub down_ptr: i32,
pub right_ptr: i32,
pub dvi_h: i32,
pub dvi_v: i32,
pub cur_h: i32,
pub cur_v: i32,
pub dvi_f: i32,
pub cur_s: i32,
pub total_stretch: Vec<i32>,
pub total_shrink: Vec<i32>,
pub last_badness: i32,
pub adjust_tail: i32,
pub pack_begin_line: i32,
pub empty_field: Word,
pub null_delimiter: Word,
pub cur_mlist: i32,
pub cur_style: i32,
pub cur_size: i32,
pub cur_mu: i32,
pub mlist_penalties: bool,
pub cur_f: i32,
pub cur_c: i32,
pub cur_i: Word,
pub magic_offset: i32,
pub cur_align: i32,
pub cur_span: i32,
pub cur_loop: i32,
pub align_ptr: i32,
pub cur_head: i32,
pub cur_tail: i32,
pub just_box: i32,
pub passive: i32,
pub printed_node: i32,
pub pass_number: i32,
pub prev_p: i32,
pub spreading: bool,
pub protruding: bool,
pub disc_stretch: i32,
pub disc_shrink: i32,
pub active_width: Vec<i32>,
pub cur_active_width: Vec<i32>,
pub background: Vec<i32>,
pub break_width: Vec<i32>,
pub no_shrink_error_yet: bool,
pub cur_p: i32,
pub second_pass: bool,
pub final_pass: bool,
pub threshold: i32,
pub minimal_demerits: Vec<i32>,
pub minimum_demerits: i32,
pub best_place: Vec<i32>,
pub best_pl_line: Vec<i32>,
pub disc_width: i32,
pub easy_line: i32,
pub last_special_line: i32,
pub first_width: i32,
pub second_width: i32,
pub first_indent: i32,
pub second_indent: i32,
pub best_bet: i32,
pub fewest_demerits: i32,
pub best_line: i32,
pub actual_looseness: i32,
pub line_diff: i32,
pub hc: Vec<i32>,
pub hn: i32,
pub ha: i32,
pub hb: i32,
pub hf: i32,
pub hu: Vec<i32>,
pub hyf_char: i32,
pub cur_lang: i32,
pub init_cur_lang: i32,
pub l_hyf: i32,
pub r_hyf: i32,
pub init_l_hyf: i32,
pub init_r_hyf: i32,
pub hyf_bchar: i32,
pub hyf: Vec<i32>,
pub init_list: i32,
pub init_lig: bool,
pub init_lft: bool,
pub hyphen_passed: i32,
pub cur_l: i32,
pub cur_r: i32,
pub cur_q: i32,
pub lig_stack: i32,
pub ligature_present: bool,
pub lft_hit: bool,
pub rt_hit: bool,
pub trie: Vec<Word>,
pub hyf_distance: Vec<i32>,
pub hyf_num: Vec<i32>,
pub hyf_next: Vec<i32>,
pub op_start: Vec<i32>,
pub hyph_word: Vec<i32>,
pub hyph_list: Vec<i32>,
pub hyph_count: i32,
pub trie_op_hash: Vec<i32>,
pub trie_used: Vec<i32>,
pub trie_op_lang: Vec<u8>,
pub trie_op_val: Vec<i32>,
pub trie_op_ptr: i32,
pub trie_c: Vec<u8>,
pub trie_o: Vec<i32>,
pub trie_l: Vec<i32>,
pub trie_r: Vec<i32>,
pub trie_ptr: i32,
pub trie_hash: Vec<i32>,
pub trie_taken: Vec<bool>,
pub trie_min: Vec<i32>,
pub trie_max: i32,
pub trie_not_ready: bool,
pub best_height_plus_depth: i32,
pub page_tail: i32,
pub page_contents: i32,
pub page_max_depth: i32,
pub best_page_break: i32,
pub least_page_cost: i32,
pub best_size: i32,
pub page_so_far: Vec<i32>,
pub last_glue: i32,
pub last_penalty: i32,
pub last_kern: i32,
pub last_node_type: i32,
pub insert_penalties: i32,
pub output_active: bool,
pub main_f: i32,
pub main_i: Word,
pub main_j: Word,
pub main_k: i32,
pub main_p: i32,
pub main_s: i32,
pub bchar: i32,
pub false_bchar: i32,
pub cancel_boundary: bool,
pub ins_disc: bool,
pub cur_box: i32,
pub after_token: i32,
pub long_help_seen: bool,
pub format_ident: i32,
pub ready_already: i32,
pub write_open: Vec<bool>,
pub write_loc: i32,
pub etex_mode: i32,
pub eof_seen: Vec<bool>,
pub lr_ptr: i32,
pub lr_problems: i32,
pub cur_dir: i32,
pub pseudo_files: i32,
pub grp_stack: Vec<i32>,
pub if_stack: Vec<i32>,
pub max_reg_num: i32,
pub max_reg_help_line: i32,
pub sa_root: Vec<i32>,
pub cur_ptr: i32,
pub sa_null: Word,
pub sa_chain: i32,
pub sa_level: i32,
pub last_line_fill: i32,
pub do_last_line_fit: bool,
pub active_node_size: i32,
pub fill_width: Vec<i32>,
pub best_pl_short: Vec<i32>,
pub best_pl_glue: Vec<i32>,
pub hyph_start: i32,
pub hyph_index: i32,
pub disc_ptr: Vec<i32>,
}

impl Tex {
pub fn new(host: Host, size: Sizes) -> Self {
Self {
host,
extra: Default::default(),
pdf: Default::default(),
keeper: None,
bad: Default::default(),
xord: zeros::<u8>((255) - (0) + 1),
xchr: zeros::<u8>((255) - (0) + 1),
name_of_file: zeros::<u8>((FILE_NAME_SIZE) - (1) + 1),
name_length: Default::default(),
buffer: zeros::<u8>((size.buf_size) - (0) + 1),
first: Default::default(),
last: Default::default(),
max_buf_stack: Default::default(),
str_pool: zeros::<u8>((size.pool_size) - (0) + 1),
str_start: zeros::<i32>((size.max_strings) - (0) + 1),
pool_ptr: Default::default(),
str_ptr: Default::default(),
init_pool_ptr: Default::default(),
init_str_ptr: Default::default(),
selector: Default::default(),
dig: zeros::<i32>((22) - (0) + 1),
tally: Default::default(),
term_offset: Default::default(),
file_offset: Default::default(),
trick_buf: zeros::<u8>((size.error_line) - (0) + 1),
trick_count: Default::default(),
first_count: Default::default(),
interaction: Default::default(),
deletions_allowed: Default::default(),
set_box_allowed: Default::default(),
history: Default::default(),
error_count: Default::default(),
help_line: zeros::<i32>((5) - (0) + 1),
help_ptr: Default::default(),
use_err_help: Default::default(),
interrupt: Default::default(),
ok_to_interrupt: Default::default(),
arith_error: Default::default(),
remainder: Default::default(),
temp_ptr: Default::default(),
mem: zeros::<Word>((size.mem_max) - (0) + 1),
lo_mem_max: Default::default(),
hi_mem_min: Default::default(),
var_used: Default::default(),
dyn_used: Default::default(),
avail: Default::default(),
mem_end: Default::default(),
rover: Default::default(),
font_in_short_display: Default::default(),
depth_threshold: Default::default(),
breadth_max: Default::default(),
nest: (0..(size.nest_size) - (0) + 1).map(|_| Default::default()).collect(),
nest_ptr: Default::default(),
max_nest_stack: Default::default(),
cur_list: Default::default(),
shown_mode: Default::default(),
old_setting: Default::default(),
sys_time: Default::default(),
sys_day: Default::default(),
sys_month: Default::default(),
sys_year: Default::default(),
eqtb: zeros::<Word>((EQTB_SIZE) - (ACTIVE_BASE) + 1),
xeq_level: zeros::<i32>((EQTB_SIZE) - (INT_BASE) + 1),
hash: zeros::<Word>((UNDEFINED_CONTROL_SEQUENCE - 1) - (HASH_BASE) + 1),
hash_used: Default::default(),
no_new_control_sequence: Default::default(),
cs_count: Default::default(),
save_stack: zeros::<Word>((size.save_size) - (0) + 1),
save_ptr: Default::default(),
max_save_stack: Default::default(),
cur_level: Default::default(),
cur_group: Default::default(),
cur_boundary: Default::default(),
mag_set: Default::default(),
cur_cmd: Default::default(),
cur_chr: Default::default(),
cur_cs: Default::default(),
cur_tok: Default::default(),
input_stack: (0..(size.stack_size) - (0) + 1).map(|_| Default::default()).collect(),
input_ptr: Default::default(),
max_in_stack: Default::default(),
cur_input: Default::default(),
in_open: Default::default(),
open_parens: Default::default(),
line: Default::default(),
line_stack: zeros::<i32>((size.max_in_open) - (1) + 1),
scanner_status: Default::default(),
warning_index: Default::default(),
def_ref: Default::default(),
param_stack: zeros::<i32>((size.param_size) - (0) + 1),
param_ptr: Default::default(),
max_param_stack: Default::default(),
align_state: Default::default(),
base_ptr: Default::default(),
par_loc: Default::default(),
par_token: Default::default(),
force_eof: Default::default(),
cur_mark: zeros::<i32>((SPLIT_BOT_MARK_CODE) - (TOP_MARK_CODE) + 1),
long_state: Default::default(),
pstack: zeros::<i32>((8) - (0) + 1),
cur_val: Default::default(),
expand_depth_count: Default::default(),
ltx_on: Default::default(),
open_links: Default::default(),
at_rest: Default::default(),
resuming: Default::default(),
in_csname: Default::default(),
cur_val_level: Default::default(),
radix: Default::default(),
cur_order: Default::default(),
read_open: zeros::<i32>((16) - (0) + 1),
cond_ptr: Default::default(),
if_limit: Default::default(),
cur_if: Default::default(),
if_line: Default::default(),
skip_line: Default::default(),
cur_name: Default::default(),
cur_area: Default::default(),
cur_ext: Default::default(),
area_delimiter: Default::default(),
ext_delimiter: Default::default(),
tex_format_default: zeros::<u8>((FORMAT_DEFAULT_LENGTH) - (1) + 1),
name_in_progress: Default::default(),
job_name: Default::default(),
log_opened: Default::default(),
output_file_name: Default::default(),
log_name: Default::default(),
font_info: zeros::<Word>((size.font_mem_size) - (0) + 1),
fmem_ptr: Default::default(),
font_ptr: Default::default(),
font_check: zeros::<Word>((size.font_max) - (FONT_BASE) + 1),
font_size: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_dsize: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_params: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_name: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_area: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_bc: zeros::<u8>((size.font_max) - (FONT_BASE) + 1),
font_ec: zeros::<u8>((size.font_max) - (FONT_BASE) + 1),
font_glue: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_used: zeros::<bool>((size.font_max) - (FONT_BASE) + 1),
hyphen_char: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
skew_char: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
bchar_label: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_bchar: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
font_false_bchar: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
char_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
width_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
height_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
depth_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
italic_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
lig_kern_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
kern_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
exten_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
param_base: zeros::<i32>((size.font_max) - (FONT_BASE) + 1),
null_character: Default::default(),
total_pages: Default::default(),
max_v: Default::default(),
max_h: Default::default(),
max_push: Default::default(),
last_bop: Default::default(),
dead_cycles: Default::default(),
doing_leaders: Default::default(),
c: Default::default(),
f: Default::default(),
rule_ht: Default::default(),
rule_dp: Default::default(),
rule_wd: Default::default(),
g: Default::default(),
lq: Default::default(),
lr: Default::default(),
dvi_buf: zeros::<u8>((size.dvi_buf_size) - (0) + 1),
half_buf: Default::default(),
dvi_limit: Default::default(),
dvi_ptr: Default::default(),
dvi_offset: Default::default(),
dvi_gone: Default::default(),
down_ptr: Default::default(),
right_ptr: Default::default(),
dvi_h: Default::default(),
dvi_v: Default::default(),
cur_h: Default::default(),
cur_v: Default::default(),
dvi_f: Default::default(),
cur_s: Default::default(),
total_stretch: zeros::<i32>((FILLL) - (NORMAL) + 1),
total_shrink: zeros::<i32>((FILLL) - (NORMAL) + 1),
last_badness: Default::default(),
adjust_tail: Default::default(),
pack_begin_line: Default::default(),
empty_field: Default::default(),
null_delimiter: Default::default(),
cur_mlist: Default::default(),
cur_style: Default::default(),
cur_size: Default::default(),
cur_mu: Default::default(),
mlist_penalties: Default::default(),
cur_f: Default::default(),
cur_c: Default::default(),
cur_i: Default::default(),
magic_offset: Default::default(),
cur_align: Default::default(),
cur_span: Default::default(),
cur_loop: Default::default(),
align_ptr: Default::default(),
cur_head: Default::default(),
cur_tail: Default::default(),
just_box: Default::default(),
passive: Default::default(),
printed_node: Default::default(),
pass_number: Default::default(),
prev_p: Default::default(),
spreading: Default::default(),
protruding: Default::default(),
disc_stretch: Default::default(),
disc_shrink: Default::default(),
active_width: zeros::<i32>((8) - (1) + 1),
cur_active_width: zeros::<i32>((8) - (1) + 1),
background: zeros::<i32>((8) - (1) + 1),
break_width: zeros::<i32>((8) - (1) + 1),
no_shrink_error_yet: Default::default(),
cur_p: Default::default(),
second_pass: Default::default(),
final_pass: Default::default(),
threshold: Default::default(),
minimal_demerits: zeros::<i32>((TIGHT_FIT) - (VERY_LOOSE_FIT) + 1),
minimum_demerits: Default::default(),
best_place: zeros::<i32>((TIGHT_FIT) - (VERY_LOOSE_FIT) + 1),
best_pl_line: zeros::<i32>((TIGHT_FIT) - (VERY_LOOSE_FIT) + 1),
disc_width: Default::default(),
easy_line: Default::default(),
last_special_line: Default::default(),
first_width: Default::default(),
second_width: Default::default(),
first_indent: Default::default(),
second_indent: Default::default(),
best_bet: Default::default(),
fewest_demerits: Default::default(),
best_line: Default::default(),
actual_looseness: Default::default(),
line_diff: Default::default(),
hc: zeros::<i32>((65) - (0) + 1),
hn: Default::default(),
ha: Default::default(),
hb: Default::default(),
hf: Default::default(),
hu: zeros::<i32>((63) - (0) + 1),
hyf_char: Default::default(),
cur_lang: Default::default(),
init_cur_lang: Default::default(),
l_hyf: Default::default(),
r_hyf: Default::default(),
init_l_hyf: Default::default(),
init_r_hyf: Default::default(),
hyf_bchar: Default::default(),
hyf: zeros::<i32>((64) - (0) + 1),
init_list: Default::default(),
init_lig: Default::default(),
init_lft: Default::default(),
hyphen_passed: Default::default(),
cur_l: Default::default(),
cur_r: Default::default(),
cur_q: Default::default(),
lig_stack: Default::default(),
ligature_present: Default::default(),
lft_hit: Default::default(),
rt_hit: Default::default(),
trie: zeros::<Word>((size.trie_size) - (0) + 1),
hyf_distance: zeros::<i32>((size.trie_op_size) - (1) + 1),
hyf_num: zeros::<i32>((size.trie_op_size) - (1) + 1),
hyf_next: zeros::<i32>((size.trie_op_size) - (1) + 1),
op_start: zeros::<i32>((255) - (0) + 1),
hyph_word: zeros::<i32>((HYPH_SIZE) - (0) + 1),
hyph_list: zeros::<i32>((HYPH_SIZE) - (0) + 1),
hyph_count: Default::default(),
trie_op_hash: zeros::<i32>((size.trie_op_size) - (-size.trie_op_size) + 1),
trie_used: zeros::<i32>((255) - (0) + 1),
trie_op_lang: zeros::<u8>((size.trie_op_size) - (1) + 1),
trie_op_val: zeros::<i32>((size.trie_op_size) - (1) + 1),
trie_op_ptr: Default::default(),
trie_c: zeros::<u8>((size.trie_size) - (0) + 1),
trie_o: zeros::<i32>((size.trie_size) - (0) + 1),
trie_l: zeros::<i32>((size.trie_size) - (0) + 1),
trie_r: zeros::<i32>((size.trie_size) - (0) + 1),
trie_ptr: Default::default(),
trie_hash: zeros::<i32>((size.trie_size) - (0) + 1),
trie_taken: zeros::<bool>((size.trie_size) - (1) + 1),
trie_min: zeros::<i32>((255) - (0) + 1),
trie_max: Default::default(),
trie_not_ready: Default::default(),
best_height_plus_depth: Default::default(),
page_tail: Default::default(),
page_contents: Default::default(),
page_max_depth: Default::default(),
best_page_break: Default::default(),
least_page_cost: Default::default(),
best_size: Default::default(),
page_so_far: zeros::<i32>((7) - (0) + 1),
last_glue: Default::default(),
last_penalty: Default::default(),
last_kern: Default::default(),
last_node_type: Default::default(),
insert_penalties: Default::default(),
output_active: Default::default(),
main_f: Default::default(),
main_i: Default::default(),
main_j: Default::default(),
main_k: Default::default(),
main_p: Default::default(),
main_s: Default::default(),
bchar: Default::default(),
false_bchar: Default::default(),
cancel_boundary: Default::default(),
ins_disc: Default::default(),
cur_box: Default::default(),
after_token: Default::default(),
long_help_seen: Default::default(),
format_ident: Default::default(),
ready_already: Default::default(),
write_open: zeros::<bool>((17) - (0) + 1),
write_loc: Default::default(),
etex_mode: Default::default(),
eof_seen: zeros::<bool>((size.max_in_open) - (1) + 1),
lr_ptr: Default::default(),
lr_problems: Default::default(),
cur_dir: Default::default(),
pseudo_files: Default::default(),
grp_stack: zeros::<i32>((size.max_in_open) - (0) + 1),
if_stack: zeros::<i32>((size.max_in_open) - (0) + 1),
max_reg_num: Default::default(),
max_reg_help_line: Default::default(),
sa_root: zeros::<i32>((MARK_VAL) - (INT_VAL) + 1),
cur_ptr: Default::default(),
sa_null: Default::default(),
sa_chain: Default::default(),
sa_level: Default::default(),
last_line_fill: Default::default(),
do_last_line_fit: Default::default(),
active_node_size: Default::default(),
fill_width: zeros::<i32>((2) - (0) + 1),
best_pl_short: zeros::<i32>((TIGHT_FIT) - (VERY_LOOSE_FIT) + 1),
best_pl_glue: zeros::<i32>((TIGHT_FIT) - (VERY_LOOSE_FIT) + 1),
hyph_start: Default::default(),
hyph_index: Default::default(),
disc_ptr: zeros::<i32>((VSPLIT_CODE) - (COPY_CODE) + 1),
size,
}
}

/// Copy what is in use, except the upper part of memory.
pub(crate) fn kept(&self) -> Self {
Self {
host: self.host.clone(),
extra: self.extra.clone(),
pdf: self.pdf.clone(),
keeper: None,
size: self.size.clone(),
bad: self.bad.clone(),
xord: self.xord.clone(),
xchr: self.xchr.clone(),
name_of_file: self.name_of_file.clone(),
name_length: self.name_length.clone(),
buffer: self.buffer[..(self.first.max(self.cur_input.limit_field + 1) + 1) as usize].to_vec(),
first: self.first.clone(),
last: self.last.clone(),
max_buf_stack: self.max_buf_stack.clone(),
str_pool: self.str_pool[..(self.pool_ptr) as usize].to_vec(),
str_start: self.str_start[..(self.str_ptr + 1) as usize].to_vec(),
pool_ptr: self.pool_ptr.clone(),
str_ptr: self.str_ptr.clone(),
init_pool_ptr: self.init_pool_ptr.clone(),
init_str_ptr: self.init_str_ptr.clone(),
selector: self.selector.clone(),
dig: self.dig.clone(),
tally: self.tally.clone(),
term_offset: self.term_offset.clone(),
file_offset: self.file_offset.clone(),
trick_buf: self.trick_buf.clone(),
trick_count: self.trick_count.clone(),
first_count: self.first_count.clone(),
interaction: self.interaction.clone(),
deletions_allowed: self.deletions_allowed.clone(),
set_box_allowed: self.set_box_allowed.clone(),
history: self.history.clone(),
error_count: self.error_count.clone(),
help_line: self.help_line.clone(),
help_ptr: self.help_ptr.clone(),
use_err_help: self.use_err_help.clone(),
interrupt: self.interrupt.clone(),
ok_to_interrupt: self.ok_to_interrupt.clone(),
arith_error: self.arith_error.clone(),
remainder: self.remainder.clone(),
temp_ptr: self.temp_ptr.clone(),
mem: self.mem[..(self.lo_mem_max + 1) as usize].to_vec(),
lo_mem_max: self.lo_mem_max.clone(),
hi_mem_min: self.hi_mem_min.clone(),
var_used: self.var_used.clone(),
dyn_used: self.dyn_used.clone(),
avail: self.avail.clone(),
mem_end: self.mem_end.clone(),
rover: self.rover.clone(),
font_in_short_display: self.font_in_short_display.clone(),
depth_threshold: self.depth_threshold.clone(),
breadth_max: self.breadth_max.clone(),
nest: self.nest[..(self.nest_ptr + 1) as usize].to_vec(),
nest_ptr: self.nest_ptr.clone(),
max_nest_stack: self.max_nest_stack.clone(),
cur_list: self.cur_list.clone(),
shown_mode: self.shown_mode.clone(),
old_setting: self.old_setting.clone(),
sys_time: self.sys_time.clone(),
sys_day: self.sys_day.clone(),
sys_month: self.sys_month.clone(),
sys_year: self.sys_year.clone(),
eqtb: self.eqtb.clone(),
xeq_level: self.xeq_level.clone(),
hash: self.hash.clone(),
hash_used: self.hash_used.clone(),
no_new_control_sequence: self.no_new_control_sequence.clone(),
cs_count: self.cs_count.clone(),
save_stack: self.save_stack[..(self.save_ptr + 1) as usize].to_vec(),
save_ptr: self.save_ptr.clone(),
max_save_stack: self.max_save_stack.clone(),
cur_level: self.cur_level.clone(),
cur_group: self.cur_group.clone(),
cur_boundary: self.cur_boundary.clone(),
mag_set: self.mag_set.clone(),
cur_cmd: self.cur_cmd.clone(),
cur_chr: self.cur_chr.clone(),
cur_cs: self.cur_cs.clone(),
cur_tok: self.cur_tok.clone(),
input_stack: self.input_stack[..(self.input_ptr + 1) as usize].to_vec(),
input_ptr: self.input_ptr.clone(),
max_in_stack: self.max_in_stack.clone(),
cur_input: self.cur_input.clone(),
in_open: self.in_open.clone(),
open_parens: self.open_parens.clone(),
line: self.line.clone(),
line_stack: self.line_stack.clone(),
scanner_status: self.scanner_status.clone(),
warning_index: self.warning_index.clone(),
def_ref: self.def_ref.clone(),
param_stack: self.param_stack[..(self.param_ptr + 1) as usize].to_vec(),
param_ptr: self.param_ptr.clone(),
max_param_stack: self.max_param_stack.clone(),
align_state: self.align_state.clone(),
base_ptr: self.base_ptr.clone(),
par_loc: self.par_loc.clone(),
par_token: self.par_token.clone(),
force_eof: self.force_eof.clone(),
cur_mark: self.cur_mark.clone(),
long_state: self.long_state.clone(),
pstack: self.pstack.clone(),
cur_val: self.cur_val.clone(),
expand_depth_count: self.expand_depth_count.clone(),
ltx_on: self.ltx_on.clone(),
open_links: self.open_links.clone(),
at_rest: self.at_rest.clone(),
resuming: self.resuming.clone(),
in_csname: self.in_csname.clone(),
cur_val_level: self.cur_val_level.clone(),
radix: self.radix.clone(),
cur_order: self.cur_order.clone(),
read_open: self.read_open.clone(),
cond_ptr: self.cond_ptr.clone(),
if_limit: self.if_limit.clone(),
cur_if: self.cur_if.clone(),
if_line: self.if_line.clone(),
skip_line: self.skip_line.clone(),
cur_name: self.cur_name.clone(),
cur_area: self.cur_area.clone(),
cur_ext: self.cur_ext.clone(),
area_delimiter: self.area_delimiter.clone(),
ext_delimiter: self.ext_delimiter.clone(),
tex_format_default: self.tex_format_default.clone(),
name_in_progress: self.name_in_progress.clone(),
job_name: self.job_name.clone(),
log_opened: self.log_opened.clone(),
output_file_name: self.output_file_name.clone(),
log_name: self.log_name.clone(),
font_info: self.font_info[..(self.fmem_ptr) as usize].to_vec(),
fmem_ptr: self.fmem_ptr.clone(),
font_ptr: self.font_ptr.clone(),
font_check: self.font_check[..(self.font_ptr + 1) as usize].to_vec(),
font_size: self.font_size[..(self.font_ptr + 1) as usize].to_vec(),
font_dsize: self.font_dsize[..(self.font_ptr + 1) as usize].to_vec(),
font_params: self.font_params[..(self.font_ptr + 1) as usize].to_vec(),
font_name: self.font_name[..(self.font_ptr + 1) as usize].to_vec(),
font_area: self.font_area[..(self.font_ptr + 1) as usize].to_vec(),
font_bc: self.font_bc[..(self.font_ptr + 1) as usize].to_vec(),
font_ec: self.font_ec[..(self.font_ptr + 1) as usize].to_vec(),
font_glue: self.font_glue[..(self.font_ptr + 1) as usize].to_vec(),
font_used: self.font_used.clone(),
hyphen_char: self.hyphen_char[..(self.font_ptr + 1) as usize].to_vec(),
skew_char: self.skew_char[..(self.font_ptr + 1) as usize].to_vec(),
bchar_label: self.bchar_label[..(self.font_ptr + 1) as usize].to_vec(),
font_bchar: self.font_bchar[..(self.font_ptr + 1) as usize].to_vec(),
font_false_bchar: self.font_false_bchar[..(self.font_ptr + 1) as usize].to_vec(),
char_base: self.char_base[..(self.font_ptr + 1) as usize].to_vec(),
width_base: self.width_base[..(self.font_ptr + 1) as usize].to_vec(),
height_base: self.height_base[..(self.font_ptr + 1) as usize].to_vec(),
depth_base: self.depth_base[..(self.font_ptr + 1) as usize].to_vec(),
italic_base: self.italic_base[..(self.font_ptr + 1) as usize].to_vec(),
lig_kern_base: self.lig_kern_base[..(self.font_ptr + 1) as usize].to_vec(),
kern_base: self.kern_base[..(self.font_ptr + 1) as usize].to_vec(),
exten_base: self.exten_base[..(self.font_ptr + 1) as usize].to_vec(),
param_base: self.param_base[..(self.font_ptr + 1) as usize].to_vec(),
null_character: self.null_character.clone(),
total_pages: self.total_pages.clone(),
max_v: self.max_v.clone(),
max_h: self.max_h.clone(),
max_push: self.max_push.clone(),
last_bop: self.last_bop.clone(),
dead_cycles: self.dead_cycles.clone(),
doing_leaders: self.doing_leaders.clone(),
c: self.c.clone(),
f: self.f.clone(),
rule_ht: self.rule_ht.clone(),
rule_dp: self.rule_dp.clone(),
rule_wd: self.rule_wd.clone(),
g: self.g.clone(),
lq: self.lq.clone(),
lr: self.lr.clone(),
dvi_buf: self.dvi_buf[..(self.dvi_ptr) as usize].to_vec(),
half_buf: self.half_buf.clone(),
dvi_limit: self.dvi_limit.clone(),
dvi_ptr: self.dvi_ptr.clone(),
dvi_offset: self.dvi_offset.clone(),
dvi_gone: self.dvi_gone.clone(),
down_ptr: self.down_ptr.clone(),
right_ptr: self.right_ptr.clone(),
dvi_h: self.dvi_h.clone(),
dvi_v: self.dvi_v.clone(),
cur_h: self.cur_h.clone(),
cur_v: self.cur_v.clone(),
dvi_f: self.dvi_f.clone(),
cur_s: self.cur_s.clone(),
total_stretch: self.total_stretch.clone(),
total_shrink: self.total_shrink.clone(),
last_badness: self.last_badness.clone(),
adjust_tail: self.adjust_tail.clone(),
pack_begin_line: self.pack_begin_line.clone(),
empty_field: self.empty_field.clone(),
null_delimiter: self.null_delimiter.clone(),
cur_mlist: self.cur_mlist.clone(),
cur_style: self.cur_style.clone(),
cur_size: self.cur_size.clone(),
cur_mu: self.cur_mu.clone(),
mlist_penalties: self.mlist_penalties.clone(),
cur_f: self.cur_f.clone(),
cur_c: self.cur_c.clone(),
cur_i: self.cur_i.clone(),
magic_offset: self.magic_offset.clone(),
cur_align: self.cur_align.clone(),
cur_span: self.cur_span.clone(),
cur_loop: self.cur_loop.clone(),
align_ptr: self.align_ptr.clone(),
cur_head: self.cur_head.clone(),
cur_tail: self.cur_tail.clone(),
just_box: self.just_box.clone(),
passive: self.passive.clone(),
printed_node: self.printed_node.clone(),
pass_number: self.pass_number.clone(),
prev_p: self.prev_p.clone(),
spreading: self.spreading.clone(),
protruding: self.protruding.clone(),
disc_stretch: self.disc_stretch.clone(),
disc_shrink: self.disc_shrink.clone(),
active_width: self.active_width.clone(),
cur_active_width: self.cur_active_width.clone(),
background: self.background.clone(),
break_width: self.break_width.clone(),
no_shrink_error_yet: self.no_shrink_error_yet.clone(),
cur_p: self.cur_p.clone(),
second_pass: self.second_pass.clone(),
final_pass: self.final_pass.clone(),
threshold: self.threshold.clone(),
minimal_demerits: self.minimal_demerits.clone(),
minimum_demerits: self.minimum_demerits.clone(),
best_place: self.best_place.clone(),
best_pl_line: self.best_pl_line.clone(),
disc_width: self.disc_width.clone(),
easy_line: self.easy_line.clone(),
last_special_line: self.last_special_line.clone(),
first_width: self.first_width.clone(),
second_width: self.second_width.clone(),
first_indent: self.first_indent.clone(),
second_indent: self.second_indent.clone(),
best_bet: self.best_bet.clone(),
fewest_demerits: self.fewest_demerits.clone(),
best_line: self.best_line.clone(),
actual_looseness: self.actual_looseness.clone(),
line_diff: self.line_diff.clone(),
hc: self.hc.clone(),
hn: self.hn.clone(),
ha: self.ha.clone(),
hb: self.hb.clone(),
hf: self.hf.clone(),
hu: self.hu.clone(),
hyf_char: self.hyf_char.clone(),
cur_lang: self.cur_lang.clone(),
init_cur_lang: self.init_cur_lang.clone(),
l_hyf: self.l_hyf.clone(),
r_hyf: self.r_hyf.clone(),
init_l_hyf: self.init_l_hyf.clone(),
init_r_hyf: self.init_r_hyf.clone(),
hyf_bchar: self.hyf_bchar.clone(),
hyf: self.hyf.clone(),
init_list: self.init_list.clone(),
init_lig: self.init_lig.clone(),
init_lft: self.init_lft.clone(),
hyphen_passed: self.hyphen_passed.clone(),
cur_l: self.cur_l.clone(),
cur_r: self.cur_r.clone(),
cur_q: self.cur_q.clone(),
lig_stack: self.lig_stack.clone(),
ligature_present: self.ligature_present.clone(),
lft_hit: self.lft_hit.clone(),
rt_hit: self.rt_hit.clone(),
trie: self.trie[..(self.trie_max + 1) as usize].to_vec(),
hyf_distance: self.hyf_distance[..(self.trie_op_ptr) as usize].to_vec(),
hyf_num: self.hyf_num[..(self.trie_op_ptr) as usize].to_vec(),
hyf_next: self.hyf_next[..(self.trie_op_ptr) as usize].to_vec(),
op_start: self.op_start.clone(),
hyph_word: self.hyph_word.clone(),
hyph_list: self.hyph_list.clone(),
hyph_count: self.hyph_count.clone(),
trie_op_hash: self.trie_op_hash[..(0) as usize].to_vec(),
trie_used: self.trie_used.clone(),
trie_op_lang: self.trie_op_lang[..(0) as usize].to_vec(),
trie_op_val: self.trie_op_val[..(0) as usize].to_vec(),
trie_op_ptr: self.trie_op_ptr.clone(),
trie_c: self.trie_c[..(0) as usize].to_vec(),
trie_o: self.trie_o[..(0) as usize].to_vec(),
trie_l: self.trie_l[..(0) as usize].to_vec(),
trie_r: self.trie_r[..(0) as usize].to_vec(),
trie_ptr: self.trie_ptr.clone(),
trie_hash: self.trie_hash[..(0) as usize].to_vec(),
trie_taken: self.trie_taken[..(0) as usize].to_vec(),
trie_min: self.trie_min.clone(),
trie_max: self.trie_max.clone(),
trie_not_ready: self.trie_not_ready.clone(),
best_height_plus_depth: self.best_height_plus_depth.clone(),
page_tail: self.page_tail.clone(),
page_contents: self.page_contents.clone(),
page_max_depth: self.page_max_depth.clone(),
best_page_break: self.best_page_break.clone(),
least_page_cost: self.least_page_cost.clone(),
best_size: self.best_size.clone(),
page_so_far: self.page_so_far.clone(),
last_glue: self.last_glue.clone(),
last_penalty: self.last_penalty.clone(),
last_kern: self.last_kern.clone(),
last_node_type: self.last_node_type.clone(),
insert_penalties: self.insert_penalties.clone(),
output_active: self.output_active.clone(),
main_f: self.main_f.clone(),
main_i: self.main_i.clone(),
main_j: self.main_j.clone(),
main_k: self.main_k.clone(),
main_p: self.main_p.clone(),
main_s: self.main_s.clone(),
bchar: self.bchar.clone(),
false_bchar: self.false_bchar.clone(),
cancel_boundary: self.cancel_boundary.clone(),
ins_disc: self.ins_disc.clone(),
cur_box: self.cur_box.clone(),
after_token: self.after_token.clone(),
long_help_seen: self.long_help_seen.clone(),
format_ident: self.format_ident.clone(),
ready_already: self.ready_already.clone(),
write_open: self.write_open.clone(),
write_loc: self.write_loc.clone(),
etex_mode: self.etex_mode.clone(),
eof_seen: self.eof_seen.clone(),
lr_ptr: self.lr_ptr.clone(),
lr_problems: self.lr_problems.clone(),
cur_dir: self.cur_dir.clone(),
pseudo_files: self.pseudo_files.clone(),
grp_stack: self.grp_stack.clone(),
if_stack: self.if_stack.clone(),
max_reg_num: self.max_reg_num.clone(),
max_reg_help_line: self.max_reg_help_line.clone(),
sa_root: self.sa_root.clone(),
cur_ptr: self.cur_ptr.clone(),
sa_null: self.sa_null.clone(),
sa_chain: self.sa_chain.clone(),
sa_level: self.sa_level.clone(),
last_line_fill: self.last_line_fill.clone(),
do_last_line_fit: self.do_last_line_fit.clone(),
active_node_size: self.active_node_size.clone(),
fill_width: self.fill_width.clone(),
best_pl_short: self.best_pl_short.clone(),
best_pl_glue: self.best_pl_glue.clone(),
hyph_start: self.hyph_start.clone(),
hyph_index: self.hyph_index.clone(),
disc_ptr: self.disc_ptr.clone(),
}
}

/// Go back to what was kept.
pub(crate) fn restore(&mut self, kept: &Self) {
self.host = kept.host.clone();
self.extra = kept.extra.clone();
self.pdf = kept.pdf.clone();
self.bad = kept.bad.clone();
self.xord[..kept.xord.len()].clone_from_slice(&kept.xord);
self.xchr[..kept.xchr.len()].clone_from_slice(&kept.xchr);
self.name_of_file[..kept.name_of_file.len()].clone_from_slice(&kept.name_of_file);
self.name_length = kept.name_length.clone();
self.buffer[..kept.buffer.len()].clone_from_slice(&kept.buffer);
self.first = kept.first.clone();
self.last = kept.last.clone();
self.max_buf_stack = kept.max_buf_stack.clone();
self.str_pool[..kept.str_pool.len()].clone_from_slice(&kept.str_pool);
self.str_start[..kept.str_start.len()].clone_from_slice(&kept.str_start);
self.pool_ptr = kept.pool_ptr.clone();
self.str_ptr = kept.str_ptr.clone();
self.init_pool_ptr = kept.init_pool_ptr.clone();
self.init_str_ptr = kept.init_str_ptr.clone();
self.selector = kept.selector.clone();
self.dig[..kept.dig.len()].clone_from_slice(&kept.dig);
self.tally = kept.tally.clone();
self.term_offset = kept.term_offset.clone();
self.file_offset = kept.file_offset.clone();
self.trick_buf[..kept.trick_buf.len()].clone_from_slice(&kept.trick_buf);
self.trick_count = kept.trick_count.clone();
self.first_count = kept.first_count.clone();
self.interaction = kept.interaction.clone();
self.deletions_allowed = kept.deletions_allowed.clone();
self.set_box_allowed = kept.set_box_allowed.clone();
self.history = kept.history.clone();
self.error_count = kept.error_count.clone();
self.help_line[..kept.help_line.len()].clone_from_slice(&kept.help_line);
self.help_ptr = kept.help_ptr.clone();
self.use_err_help = kept.use_err_help.clone();
self.interrupt = kept.interrupt.clone();
self.ok_to_interrupt = kept.ok_to_interrupt.clone();
self.arith_error = kept.arith_error.clone();
self.remainder = kept.remainder.clone();
self.temp_ptr = kept.temp_ptr.clone();
self.mem[..kept.mem.len()].clone_from_slice(&kept.mem);
self.lo_mem_max = kept.lo_mem_max.clone();
self.hi_mem_min = kept.hi_mem_min.clone();
self.var_used = kept.var_used.clone();
self.dyn_used = kept.dyn_used.clone();
self.avail = kept.avail.clone();
self.mem_end = kept.mem_end.clone();
self.rover = kept.rover.clone();
self.font_in_short_display = kept.font_in_short_display.clone();
self.depth_threshold = kept.depth_threshold.clone();
self.breadth_max = kept.breadth_max.clone();
self.nest[..kept.nest.len()].clone_from_slice(&kept.nest);
self.nest_ptr = kept.nest_ptr.clone();
self.max_nest_stack = kept.max_nest_stack.clone();
self.cur_list = kept.cur_list.clone();
self.shown_mode = kept.shown_mode.clone();
self.old_setting = kept.old_setting.clone();
self.sys_time = kept.sys_time.clone();
self.sys_day = kept.sys_day.clone();
self.sys_month = kept.sys_month.clone();
self.sys_year = kept.sys_year.clone();
self.eqtb[..kept.eqtb.len()].clone_from_slice(&kept.eqtb);
self.xeq_level[..kept.xeq_level.len()].clone_from_slice(&kept.xeq_level);
self.hash[..kept.hash.len()].clone_from_slice(&kept.hash);
self.hash_used = kept.hash_used.clone();
self.no_new_control_sequence = kept.no_new_control_sequence.clone();
self.cs_count = kept.cs_count.clone();
self.save_stack[..kept.save_stack.len()].clone_from_slice(&kept.save_stack);
self.save_ptr = kept.save_ptr.clone();
self.max_save_stack = kept.max_save_stack.clone();
self.cur_level = kept.cur_level.clone();
self.cur_group = kept.cur_group.clone();
self.cur_boundary = kept.cur_boundary.clone();
self.mag_set = kept.mag_set.clone();
self.cur_cmd = kept.cur_cmd.clone();
self.cur_chr = kept.cur_chr.clone();
self.cur_cs = kept.cur_cs.clone();
self.cur_tok = kept.cur_tok.clone();
self.input_stack[..kept.input_stack.len()].clone_from_slice(&kept.input_stack);
self.input_ptr = kept.input_ptr.clone();
self.max_in_stack = kept.max_in_stack.clone();
self.cur_input = kept.cur_input.clone();
self.in_open = kept.in_open.clone();
self.open_parens = kept.open_parens.clone();
self.line = kept.line.clone();
self.line_stack[..kept.line_stack.len()].clone_from_slice(&kept.line_stack);
self.scanner_status = kept.scanner_status.clone();
self.warning_index = kept.warning_index.clone();
self.def_ref = kept.def_ref.clone();
self.param_stack[..kept.param_stack.len()].clone_from_slice(&kept.param_stack);
self.param_ptr = kept.param_ptr.clone();
self.max_param_stack = kept.max_param_stack.clone();
self.align_state = kept.align_state.clone();
self.base_ptr = kept.base_ptr.clone();
self.par_loc = kept.par_loc.clone();
self.par_token = kept.par_token.clone();
self.force_eof = kept.force_eof.clone();
self.cur_mark[..kept.cur_mark.len()].clone_from_slice(&kept.cur_mark);
self.long_state = kept.long_state.clone();
self.pstack[..kept.pstack.len()].clone_from_slice(&kept.pstack);
self.cur_val = kept.cur_val.clone();
self.expand_depth_count = kept.expand_depth_count.clone();
self.ltx_on = kept.ltx_on.clone();
self.open_links = kept.open_links.clone();
self.at_rest = kept.at_rest.clone();
self.resuming = kept.resuming.clone();
self.in_csname = kept.in_csname.clone();
self.cur_val_level = kept.cur_val_level.clone();
self.radix = kept.radix.clone();
self.cur_order = kept.cur_order.clone();
self.read_open[..kept.read_open.len()].clone_from_slice(&kept.read_open);
self.cond_ptr = kept.cond_ptr.clone();
self.if_limit = kept.if_limit.clone();
self.cur_if = kept.cur_if.clone();
self.if_line = kept.if_line.clone();
self.skip_line = kept.skip_line.clone();
self.cur_name = kept.cur_name.clone();
self.cur_area = kept.cur_area.clone();
self.cur_ext = kept.cur_ext.clone();
self.area_delimiter = kept.area_delimiter.clone();
self.ext_delimiter = kept.ext_delimiter.clone();
self.tex_format_default[..kept.tex_format_default.len()].clone_from_slice(&kept.tex_format_default);
self.name_in_progress = kept.name_in_progress.clone();
self.job_name = kept.job_name.clone();
self.log_opened = kept.log_opened.clone();
self.output_file_name = kept.output_file_name.clone();
self.log_name = kept.log_name.clone();
self.font_info[..kept.font_info.len()].clone_from_slice(&kept.font_info);
self.fmem_ptr = kept.fmem_ptr.clone();
self.font_ptr = kept.font_ptr.clone();
self.font_check[..kept.font_check.len()].clone_from_slice(&kept.font_check);
self.font_size[..kept.font_size.len()].clone_from_slice(&kept.font_size);
self.font_dsize[..kept.font_dsize.len()].clone_from_slice(&kept.font_dsize);
self.font_params[..kept.font_params.len()].clone_from_slice(&kept.font_params);
self.font_name[..kept.font_name.len()].clone_from_slice(&kept.font_name);
self.font_area[..kept.font_area.len()].clone_from_slice(&kept.font_area);
self.font_bc[..kept.font_bc.len()].clone_from_slice(&kept.font_bc);
self.font_ec[..kept.font_ec.len()].clone_from_slice(&kept.font_ec);
self.font_glue[..kept.font_glue.len()].clone_from_slice(&kept.font_glue);
self.font_used[..kept.font_used.len()].clone_from_slice(&kept.font_used);
self.hyphen_char[..kept.hyphen_char.len()].clone_from_slice(&kept.hyphen_char);
self.skew_char[..kept.skew_char.len()].clone_from_slice(&kept.skew_char);
self.bchar_label[..kept.bchar_label.len()].clone_from_slice(&kept.bchar_label);
self.font_bchar[..kept.font_bchar.len()].clone_from_slice(&kept.font_bchar);
self.font_false_bchar[..kept.font_false_bchar.len()].clone_from_slice(&kept.font_false_bchar);
self.char_base[..kept.char_base.len()].clone_from_slice(&kept.char_base);
self.width_base[..kept.width_base.len()].clone_from_slice(&kept.width_base);
self.height_base[..kept.height_base.len()].clone_from_slice(&kept.height_base);
self.depth_base[..kept.depth_base.len()].clone_from_slice(&kept.depth_base);
self.italic_base[..kept.italic_base.len()].clone_from_slice(&kept.italic_base);
self.lig_kern_base[..kept.lig_kern_base.len()].clone_from_slice(&kept.lig_kern_base);
self.kern_base[..kept.kern_base.len()].clone_from_slice(&kept.kern_base);
self.exten_base[..kept.exten_base.len()].clone_from_slice(&kept.exten_base);
self.param_base[..kept.param_base.len()].clone_from_slice(&kept.param_base);
self.null_character = kept.null_character.clone();
self.total_pages = kept.total_pages.clone();
self.max_v = kept.max_v.clone();
self.max_h = kept.max_h.clone();
self.max_push = kept.max_push.clone();
self.last_bop = kept.last_bop.clone();
self.dead_cycles = kept.dead_cycles.clone();
self.doing_leaders = kept.doing_leaders.clone();
self.c = kept.c.clone();
self.f = kept.f.clone();
self.rule_ht = kept.rule_ht.clone();
self.rule_dp = kept.rule_dp.clone();
self.rule_wd = kept.rule_wd.clone();
self.g = kept.g.clone();
self.lq = kept.lq.clone();
self.lr = kept.lr.clone();
self.dvi_buf[..kept.dvi_buf.len()].clone_from_slice(&kept.dvi_buf);
self.half_buf = kept.half_buf.clone();
self.dvi_limit = kept.dvi_limit.clone();
self.dvi_ptr = kept.dvi_ptr.clone();
self.dvi_offset = kept.dvi_offset.clone();
self.dvi_gone = kept.dvi_gone.clone();
self.down_ptr = kept.down_ptr.clone();
self.right_ptr = kept.right_ptr.clone();
self.dvi_h = kept.dvi_h.clone();
self.dvi_v = kept.dvi_v.clone();
self.cur_h = kept.cur_h.clone();
self.cur_v = kept.cur_v.clone();
self.dvi_f = kept.dvi_f.clone();
self.cur_s = kept.cur_s.clone();
self.total_stretch[..kept.total_stretch.len()].clone_from_slice(&kept.total_stretch);
self.total_shrink[..kept.total_shrink.len()].clone_from_slice(&kept.total_shrink);
self.last_badness = kept.last_badness.clone();
self.adjust_tail = kept.adjust_tail.clone();
self.pack_begin_line = kept.pack_begin_line.clone();
self.empty_field = kept.empty_field.clone();
self.null_delimiter = kept.null_delimiter.clone();
self.cur_mlist = kept.cur_mlist.clone();
self.cur_style = kept.cur_style.clone();
self.cur_size = kept.cur_size.clone();
self.cur_mu = kept.cur_mu.clone();
self.mlist_penalties = kept.mlist_penalties.clone();
self.cur_f = kept.cur_f.clone();
self.cur_c = kept.cur_c.clone();
self.cur_i = kept.cur_i.clone();
self.magic_offset = kept.magic_offset.clone();
self.cur_align = kept.cur_align.clone();
self.cur_span = kept.cur_span.clone();
self.cur_loop = kept.cur_loop.clone();
self.align_ptr = kept.align_ptr.clone();
self.cur_head = kept.cur_head.clone();
self.cur_tail = kept.cur_tail.clone();
self.just_box = kept.just_box.clone();
self.passive = kept.passive.clone();
self.printed_node = kept.printed_node.clone();
self.pass_number = kept.pass_number.clone();
self.prev_p = kept.prev_p.clone();
self.spreading = kept.spreading.clone();
self.protruding = kept.protruding.clone();
self.disc_stretch = kept.disc_stretch.clone();
self.disc_shrink = kept.disc_shrink.clone();
self.active_width[..kept.active_width.len()].clone_from_slice(&kept.active_width);
self.cur_active_width[..kept.cur_active_width.len()].clone_from_slice(&kept.cur_active_width);
self.background[..kept.background.len()].clone_from_slice(&kept.background);
self.break_width[..kept.break_width.len()].clone_from_slice(&kept.break_width);
self.no_shrink_error_yet = kept.no_shrink_error_yet.clone();
self.cur_p = kept.cur_p.clone();
self.second_pass = kept.second_pass.clone();
self.final_pass = kept.final_pass.clone();
self.threshold = kept.threshold.clone();
self.minimal_demerits[..kept.minimal_demerits.len()].clone_from_slice(&kept.minimal_demerits);
self.minimum_demerits = kept.minimum_demerits.clone();
self.best_place[..kept.best_place.len()].clone_from_slice(&kept.best_place);
self.best_pl_line[..kept.best_pl_line.len()].clone_from_slice(&kept.best_pl_line);
self.disc_width = kept.disc_width.clone();
self.easy_line = kept.easy_line.clone();
self.last_special_line = kept.last_special_line.clone();
self.first_width = kept.first_width.clone();
self.second_width = kept.second_width.clone();
self.first_indent = kept.first_indent.clone();
self.second_indent = kept.second_indent.clone();
self.best_bet = kept.best_bet.clone();
self.fewest_demerits = kept.fewest_demerits.clone();
self.best_line = kept.best_line.clone();
self.actual_looseness = kept.actual_looseness.clone();
self.line_diff = kept.line_diff.clone();
self.hc[..kept.hc.len()].clone_from_slice(&kept.hc);
self.hn = kept.hn.clone();
self.ha = kept.ha.clone();
self.hb = kept.hb.clone();
self.hf = kept.hf.clone();
self.hu[..kept.hu.len()].clone_from_slice(&kept.hu);
self.hyf_char = kept.hyf_char.clone();
self.cur_lang = kept.cur_lang.clone();
self.init_cur_lang = kept.init_cur_lang.clone();
self.l_hyf = kept.l_hyf.clone();
self.r_hyf = kept.r_hyf.clone();
self.init_l_hyf = kept.init_l_hyf.clone();
self.init_r_hyf = kept.init_r_hyf.clone();
self.hyf_bchar = kept.hyf_bchar.clone();
self.hyf[..kept.hyf.len()].clone_from_slice(&kept.hyf);
self.init_list = kept.init_list.clone();
self.init_lig = kept.init_lig.clone();
self.init_lft = kept.init_lft.clone();
self.hyphen_passed = kept.hyphen_passed.clone();
self.cur_l = kept.cur_l.clone();
self.cur_r = kept.cur_r.clone();
self.cur_q = kept.cur_q.clone();
self.lig_stack = kept.lig_stack.clone();
self.ligature_present = kept.ligature_present.clone();
self.lft_hit = kept.lft_hit.clone();
self.rt_hit = kept.rt_hit.clone();
self.trie[..kept.trie.len()].clone_from_slice(&kept.trie);
self.hyf_distance[..kept.hyf_distance.len()].clone_from_slice(&kept.hyf_distance);
self.hyf_num[..kept.hyf_num.len()].clone_from_slice(&kept.hyf_num);
self.hyf_next[..kept.hyf_next.len()].clone_from_slice(&kept.hyf_next);
self.op_start[..kept.op_start.len()].clone_from_slice(&kept.op_start);
self.hyph_word[..kept.hyph_word.len()].clone_from_slice(&kept.hyph_word);
self.hyph_list[..kept.hyph_list.len()].clone_from_slice(&kept.hyph_list);
self.hyph_count = kept.hyph_count.clone();
self.trie_op_hash[..kept.trie_op_hash.len()].clone_from_slice(&kept.trie_op_hash);
self.trie_used[..kept.trie_used.len()].clone_from_slice(&kept.trie_used);
self.trie_op_lang[..kept.trie_op_lang.len()].clone_from_slice(&kept.trie_op_lang);
self.trie_op_val[..kept.trie_op_val.len()].clone_from_slice(&kept.trie_op_val);
self.trie_op_ptr = kept.trie_op_ptr.clone();
self.trie_c[..kept.trie_c.len()].clone_from_slice(&kept.trie_c);
self.trie_o[..kept.trie_o.len()].clone_from_slice(&kept.trie_o);
self.trie_l[..kept.trie_l.len()].clone_from_slice(&kept.trie_l);
self.trie_r[..kept.trie_r.len()].clone_from_slice(&kept.trie_r);
self.trie_ptr = kept.trie_ptr.clone();
self.trie_hash[..kept.trie_hash.len()].clone_from_slice(&kept.trie_hash);
self.trie_taken[..kept.trie_taken.len()].clone_from_slice(&kept.trie_taken);
self.trie_min[..kept.trie_min.len()].clone_from_slice(&kept.trie_min);
self.trie_max = kept.trie_max.clone();
self.trie_not_ready = kept.trie_not_ready.clone();
self.best_height_plus_depth = kept.best_height_plus_depth.clone();
self.page_tail = kept.page_tail.clone();
self.page_contents = kept.page_contents.clone();
self.page_max_depth = kept.page_max_depth.clone();
self.best_page_break = kept.best_page_break.clone();
self.least_page_cost = kept.least_page_cost.clone();
self.best_size = kept.best_size.clone();
self.page_so_far[..kept.page_so_far.len()].clone_from_slice(&kept.page_so_far);
self.last_glue = kept.last_glue.clone();
self.last_penalty = kept.last_penalty.clone();
self.last_kern = kept.last_kern.clone();
self.last_node_type = kept.last_node_type.clone();
self.insert_penalties = kept.insert_penalties.clone();
self.output_active = kept.output_active.clone();
self.main_f = kept.main_f.clone();
self.main_i = kept.main_i.clone();
self.main_j = kept.main_j.clone();
self.main_k = kept.main_k.clone();
self.main_p = kept.main_p.clone();
self.main_s = kept.main_s.clone();
self.bchar = kept.bchar.clone();
self.false_bchar = kept.false_bchar.clone();
self.cancel_boundary = kept.cancel_boundary.clone();
self.ins_disc = kept.ins_disc.clone();
self.cur_box = kept.cur_box.clone();
self.after_token = kept.after_token.clone();
self.long_help_seen = kept.long_help_seen.clone();
self.format_ident = kept.format_ident.clone();
self.ready_already = kept.ready_already.clone();
self.write_open[..kept.write_open.len()].clone_from_slice(&kept.write_open);
self.write_loc = kept.write_loc.clone();
self.etex_mode = kept.etex_mode.clone();
self.eof_seen[..kept.eof_seen.len()].clone_from_slice(&kept.eof_seen);
self.lr_ptr = kept.lr_ptr.clone();
self.lr_problems = kept.lr_problems.clone();
self.cur_dir = kept.cur_dir.clone();
self.pseudo_files = kept.pseudo_files.clone();
self.grp_stack[..kept.grp_stack.len()].clone_from_slice(&kept.grp_stack);
self.if_stack[..kept.if_stack.len()].clone_from_slice(&kept.if_stack);
self.max_reg_num = kept.max_reg_num.clone();
self.max_reg_help_line = kept.max_reg_help_line.clone();
self.sa_root[..kept.sa_root.len()].clone_from_slice(&kept.sa_root);
self.cur_ptr = kept.cur_ptr.clone();
self.sa_null = kept.sa_null.clone();
self.sa_chain = kept.sa_chain.clone();
self.sa_level = kept.sa_level.clone();
self.last_line_fill = kept.last_line_fill.clone();
self.do_last_line_fit = kept.do_last_line_fit.clone();
self.active_node_size = kept.active_node_size.clone();
self.fill_width[..kept.fill_width.len()].clone_from_slice(&kept.fill_width);
self.best_pl_short[..kept.best_pl_short.len()].clone_from_slice(&kept.best_pl_short);
self.best_pl_glue[..kept.best_pl_glue.len()].clone_from_slice(&kept.best_pl_glue);
self.hyph_start = kept.hyph_start.clone();
self.hyph_index = kept.hyph_index.clone();
self.disc_ptr[..kept.disc_ptr.len()].clone_from_slice(&kept.disc_ptr);
}

pub fn initialize(&mut self) {
let mut i: i32 = Default::default();
let mut k: i32 = Default::default();
let mut z: i32 = Default::default();
self.xchr[32] = 32;
self.xchr[33] = 33;
self.xchr[34] = 34;
self.xchr[35] = 35;
self.xchr[36] = 36;
self.xchr[37] = 37;
self.xchr[38] = 38;
self.xchr[39] = 39;
self.xchr[40] = 40;
self.xchr[41] = 41;
self.xchr[42] = 42;
self.xchr[43] = 43;
self.xchr[44] = 44;
self.xchr[45] = 45;
self.xchr[46] = 46;
self.xchr[47] = 47;
self.xchr[48] = 48;
self.xchr[49] = 49;
self.xchr[50] = 50;
self.xchr[51] = 51;
self.xchr[52] = 52;
self.xchr[53] = 53;
self.xchr[54] = 54;
self.xchr[55] = 55;
self.xchr[56] = 56;
self.xchr[57] = 57;
self.xchr[58] = 58;
self.xchr[59] = 59;
self.xchr[60] = 60;
self.xchr[61] = 61;
self.xchr[62] = 62;
self.xchr[63] = 63;
self.xchr[64] = 64;
self.xchr[65] = 65;
self.xchr[66] = 66;
self.xchr[67] = 67;
self.xchr[68] = 68;
self.xchr[69] = 69;
self.xchr[70] = 70;
self.xchr[71] = 71;
self.xchr[72] = 72;
self.xchr[73] = 73;
self.xchr[74] = 74;
self.xchr[75] = 75;
self.xchr[76] = 76;
self.xchr[77] = 77;
self.xchr[78] = 78;
self.xchr[79] = 79;
self.xchr[80] = 80;
self.xchr[81] = 81;
self.xchr[82] = 82;
self.xchr[83] = 83;
self.xchr[84] = 84;
self.xchr[85] = 85;
self.xchr[86] = 86;
self.xchr[87] = 87;
self.xchr[88] = 88;
self.xchr[89] = 89;
self.xchr[90] = 90;
self.xchr[91] = 91;
self.xchr[92] = 92;
self.xchr[93] = 93;
self.xchr[94] = 94;
self.xchr[95] = 95;
self.xchr[96] = 96;
self.xchr[97] = 97;
self.xchr[98] = 98;
self.xchr[99] = 99;
self.xchr[100] = 100;
self.xchr[101] = 101;
self.xchr[102] = 102;
self.xchr[103] = 103;
self.xchr[104] = 104;
self.xchr[105] = 105;
self.xchr[106] = 106;
self.xchr[107] = 107;
self.xchr[108] = 108;
self.xchr[109] = 109;
self.xchr[110] = 110;
self.xchr[111] = 111;
self.xchr[112] = 112;
self.xchr[113] = 113;
self.xchr[114] = 114;
self.xchr[115] = 115;
self.xchr[116] = 116;
self.xchr[117] = 117;
self.xchr[118] = 118;
self.xchr[119] = 119;
self.xchr[120] = 120;
self.xchr[121] = 121;
self.xchr[122] = 122;
self.xchr[123] = 123;
self.xchr[124] = 124;
self.xchr[125] = 125;
self.xchr[126] = 126;
for t96 in 0..=31 { i = t96;
self.xchr[i as usize] = (i) as u8;
}
for t98 in 127..=255 { i = t98;
self.xchr[i as usize] = (i) as u8;
}
for t100 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR { i = t100;
self.xord[usize::from((i) as u8)] = (INVALID_CODE) as u8;
}
for t102 in 128..=255 { i = t102;
let t103 = usize::from(self.xchr[i as usize]);
let t104 = (i) as u8;
self.xord[t103] = t104;
}
for t105 in 0..=126 { i = t105;
let t106 = usize::from(self.xchr[i as usize]);
let t107 = (i) as u8;
self.xord[t106] = t107;
}
self.interaction = ERROR_STOP_MODE;
self.deletions_allowed = true;
self.set_box_allowed = true;
self.error_count = 0;
self.help_ptr = 0;
self.use_err_help = false;
self.interrupt = 0;
self.ok_to_interrupt = true;
self.nest_ptr = 0;
self.max_nest_stack = 0;
self.cur_list.mode_field = VMODE;
self.cur_list.head_field = self.size.mem_top - 1;
self.cur_list.tail_field = self.size.mem_top - 1;
self.cur_list.etex_aux_field = 0;
self.cur_list.aux_field.set_int(-65536000);
self.cur_list.ml_field = 0;
self.cur_list.pg_field = 0;
self.shown_mode = 0;
self.page_contents = EMPTY;
self.page_tail = self.size.mem_top - 2;
self.mem[(self.size.mem_top - 2) as usize].set_rh(0);
self.last_glue = 268435455;
self.last_penalty = 0;
self.last_kern = 0;
self.last_node_type = -1;
self.page_so_far[7] = 0;
self.page_max_depth = 0;
for t110 in INT_BASE..=EQTB_SIZE { k = t110;
self.xeq_level[(k - INT_BASE) as usize] = LEVEL_ONE;
}
self.no_new_control_sequence = true;
self.hash[(HASH_BASE - HASH_BASE) as usize].set_lh(0);
self.hash[(HASH_BASE - HASH_BASE) as usize].set_rh(0);
for t114 in HASH_BASE + 1..=UNDEFINED_CONTROL_SEQUENCE - 1 { k = t114;
let t115 = (k - HASH_BASE) as usize;
let t116 = self.hash[(HASH_BASE - HASH_BASE) as usize];
self.hash[t115] = t116;
}
self.save_ptr = 0;
self.cur_level = LEVEL_ONE;
self.cur_group = BOTTOM_LEVEL;
self.cur_boundary = 0;
self.max_save_stack = 0;
self.mag_set = 0;
self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
self.cur_mark[(SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
self.cur_val = 0;
self.cur_val_level = INT_VAL;
self.radix = 0;
self.cur_order = NORMAL;
for t122 in 0..=16 { k = t122;
self.read_open[k as usize] = CLOSED;
}
self.cond_ptr = 0;
self.if_limit = NORMAL;
self.cur_if = 0;
self.if_line = 0;
self.tex_format_default = b"TeXformats:plain.fmt".to_vec();
for t124 in FONT_BASE..=self.size.font_max { k = t124;
self.font_used[(k - FONT_BASE) as usize] = false;
}
self.null_character.set_b0(MIN_QUARTERWORD);
self.null_character.set_b1(MIN_QUARTERWORD);
self.null_character.set_b2(MIN_QUARTERWORD);
self.null_character.set_b3(MIN_QUARTERWORD);
self.total_pages = 0;
self.max_v = 0;
self.max_h = 0;
self.max_push = 0;
self.last_bop = -1;
self.doing_leaders = false;
self.dead_cycles = 0;
self.cur_s = -1;
self.half_buf = self.size.dvi_buf_size / 2;
self.dvi_limit = self.size.dvi_buf_size;
self.dvi_ptr = 0;
self.dvi_offset = 0;
self.dvi_gone = 0;
self.down_ptr = 0;
self.right_ptr = 0;
self.adjust_tail = 0;
self.last_badness = 0;
self.pack_begin_line = 0;
self.empty_field.set_rh(EMPTY);
self.empty_field.set_lh(0);
self.null_delimiter.set_b0(0);
self.null_delimiter.set_b1(MIN_QUARTERWORD);
self.null_delimiter.set_b2(0);
self.null_delimiter.set_b3(MIN_QUARTERWORD);
self.align_ptr = 0;
self.cur_align = 0;
self.cur_span = 0;
self.cur_loop = 0;
self.cur_head = 0;
self.cur_tail = 0;
for t126 in 0..=HYPH_SIZE { z = t126;
self.hyph_word[z as usize] = 0;
self.hyph_list[z as usize] = 0;
}
self.hyph_count = 0;
self.output_active = false;
self.insert_penalties = 0;
self.ligature_present = false;
self.cancel_boundary = false;
self.lft_hit = false;
self.rt_hit = false;
self.ins_disc = false;
self.after_token = 0;
self.long_help_seen = false;
self.format_ident = 0;
for t129 in 0..=17 { k = t129;
self.write_open[k as usize] = false;
}
self.lr_ptr = 0;
self.lr_problems = 0;
self.cur_dir = LEFT_TO_RIGHT;
self.pseudo_files = 0;
self.sa_root[(MARK_VAL - INT_VAL) as usize] = 0;
self.sa_null.set_lh(0);
self.sa_null.set_rh(0);
self.sa_chain = 0;
self.sa_level = LEVEL_ZERO;
self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize] = 0;
self.disc_ptr[(VSPLIT_CODE - COPY_CODE) as usize] = 0;
for t134 in self.size.mem_bot + 1..=(((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1 { k = t134;
self.mem[k as usize].set_int(0);
}
k = self.size.mem_bot;
while k <= ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1) {
self.mem[k as usize].set_rh(0 + 1);
self.mem[k as usize].set_b0(NORMAL);
self.mem[k as usize].set_b1(NORMAL);
k = k + GLUE_SPEC_SIZE;
}
self.mem[((self.size.mem_bot + GLUE_SPEC_SIZE) + 2) as usize].set_int(65536);
self.mem[(self.size.mem_bot + GLUE_SPEC_SIZE) as usize].set_b0(FIL);
self.mem[(((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + 2) as usize].set_int(65536);
self.mem[((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) as usize].set_b0(FILL);
self.mem[((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + 2) as usize].set_int(65536);
self.mem[(((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) as usize].set_b0(FIL);
self.mem[((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + 3) as usize].set_int(65536);
self.mem[(((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) as usize].set_b1(FIL);
self.mem[(((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + 2) as usize].set_int(-65536);
self.mem[((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) as usize].set_b0(FIL);
self.rover = ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1) + 1;
let t149 = self.rover as usize;
self.mem[t149].set_rh(268435455);
let t150 = self.rover as usize;
self.mem[t150].set_lh(1000);
let t151 = (self.rover + 1) as usize;
let t152 = self.rover;
self.mem[t151].set_lh(t152);
let t153 = (self.rover + 1) as usize;
let t154 = self.rover;
self.mem[t153].set_rh(t154);
self.lo_mem_max = self.rover + 1000;
let t155 = self.lo_mem_max as usize;
self.mem[t155].set_rh(0);
let t156 = self.lo_mem_max as usize;
self.mem[t156].set_lh(0);
for t157 in self.size.mem_top - 13..=self.size.mem_top { k = t157;
let t158 = k as usize;
let t159 = self.mem[self.lo_mem_max as usize];
self.mem[t158] = t159;
}
self.mem[(self.size.mem_top - 10) as usize].set_lh(4095 + FROZEN_END_TEMPLATE);
self.mem[(self.size.mem_top - 9) as usize].set_rh(MAX_QUARTERWORD + 1);
self.mem[(self.size.mem_top - 9) as usize].set_lh(0);
self.mem[(self.size.mem_top - 7) as usize].set_b0(HYPHENATED);
self.mem[((self.size.mem_top - 7) + 1) as usize].set_lh(268435455);
self.mem[(self.size.mem_top - 7) as usize].set_b1(0);
self.mem[self.size.mem_top as usize].set_b1(255 + MIN_QUARTERWORD);
self.mem[self.size.mem_top as usize].set_b0(SPLIT_UP);
self.mem[self.size.mem_top as usize].set_rh(self.size.mem_top);
self.mem[(self.size.mem_top - 2) as usize].set_b0(GLUE_NODE);
self.mem[(self.size.mem_top - 2) as usize].set_b1(NORMAL);
self.avail = 0;
self.mem_end = self.size.mem_top;
self.hi_mem_min = self.size.mem_top - 13;
self.var_used = (((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1) + 1) - self.size.mem_bot;
self.dyn_used = HI_MEM_STAT_USAGE;
self.eqtb[(UNDEFINED_CONTROL_SEQUENCE - ACTIVE_BASE) as usize].set_b0(UNDEFINED_CS);
self.eqtb[(UNDEFINED_CONTROL_SEQUENCE - ACTIVE_BASE) as usize].set_rh(0);
self.eqtb[(UNDEFINED_CONTROL_SEQUENCE - ACTIVE_BASE) as usize].set_b1(LEVEL_ZERO);
for t174 in ACTIVE_BASE..=UNDEFINED_CONTROL_SEQUENCE - 1 { k = t174;
let t175 = (k - ACTIVE_BASE) as usize;
let t176 = self.eqtb[(UNDEFINED_CONTROL_SEQUENCE - ACTIVE_BASE) as usize];
self.eqtb[t175] = t176;
}
self.eqtb[(GLUE_BASE - ACTIVE_BASE) as usize].set_rh(self.size.mem_bot);
self.eqtb[(GLUE_BASE - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
self.eqtb[(GLUE_BASE - ACTIVE_BASE) as usize].set_b0(GLUE_REF);
for t180 in GLUE_BASE + 1..=LOCAL_BASE - 1 { k = t180;
let t181 = (k - ACTIVE_BASE) as usize;
let t182 = self.eqtb[(GLUE_BASE - ACTIVE_BASE) as usize];
self.eqtb[t181] = t182;
}
let t183 = self.size.mem_bot as usize;
let t184 = (self.mem[self.size.mem_bot as usize].rh() + LOCAL_BASE) - GLUE_BASE;
self.mem[t183].set_rh(t184);
self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].set_rh(0);
self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].set_b0(SHAPE_REF);
self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
for t188 in ETEX_PEN_BASE..=ETEX_PENS - 1 { k = t188;
let t189 = (k - ACTIVE_BASE) as usize;
let t190 = self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize];
self.eqtb[t189] = t190;
}
for t191 in OUTPUT_ROUTINE_LOC..=TOKS_BASE + 255 { k = t191;
let t192 = (k - ACTIVE_BASE) as usize;
let t193 = self.eqtb[(UNDEFINED_CONTROL_SEQUENCE - ACTIVE_BASE) as usize];
self.eqtb[t192] = t193;
}
self.eqtb[(BOX_BASE + 0 - ACTIVE_BASE) as usize].set_rh(0);
self.eqtb[(BOX_BASE - ACTIVE_BASE) as usize].set_b0(BOX_REF);
self.eqtb[(BOX_BASE - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
for t197 in BOX_BASE + 1..=BOX_BASE + 255 { k = t197;
let t198 = (k - ACTIVE_BASE) as usize;
let t199 = self.eqtb[(BOX_BASE - ACTIVE_BASE) as usize];
self.eqtb[t198] = t199;
}
self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].set_rh(FONT_BASE);
self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].set_b0(DATA);
self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
for t203 in MATH_FONT_BASE..=MATH_FONT_BASE + 47 { k = t203;
let t204 = (k - ACTIVE_BASE) as usize;
let t205 = self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize];
self.eqtb[t204] = t205;
}
self.eqtb[(CAT_CODE_BASE - ACTIVE_BASE) as usize].set_rh(0);
self.eqtb[(CAT_CODE_BASE - ACTIVE_BASE) as usize].set_b0(DATA);
self.eqtb[(CAT_CODE_BASE - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
for t209 in CAT_CODE_BASE + 1..=INT_BASE - 1 { k = t209;
let t210 = (k - ACTIVE_BASE) as usize;
let t211 = self.eqtb[(CAT_CODE_BASE - ACTIVE_BASE) as usize];
self.eqtb[t210] = t211;
}
for t212 in 0..=255 { k = t212;
self.eqtb[(CAT_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(OTHER_CHAR);
self.eqtb[(MATH_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(k + 0);
self.eqtb[(SF_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(1000);
}
self.eqtb[(CAT_CODE_BASE + CARRIAGE_RETURN - ACTIVE_BASE) as usize].set_rh(CAR_RET);
self.eqtb[(CAT_CODE_BASE + 32 - ACTIVE_BASE) as usize].set_rh(SPACER);
self.eqtb[(CAT_CODE_BASE + 92 - ACTIVE_BASE) as usize].set_rh(ESCAPE);
self.eqtb[(CAT_CODE_BASE + 37 - ACTIVE_BASE) as usize].set_rh(COMMENT);
self.eqtb[(CAT_CODE_BASE + INVALID_CODE - ACTIVE_BASE) as usize].set_rh(INVALID_CHAR);
self.eqtb[(CAT_CODE_BASE + NULL_CODE - ACTIVE_BASE) as usize].set_rh(IGNORE);
for t222 in 48..=57 { k = t222;
self.eqtb[(MATH_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh((k + 28672) + 0);
}
for t224 in 65..=90 { k = t224;
self.eqtb[(CAT_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(LETTER);
self.eqtb[(((CAT_CODE_BASE + k) + 97) - 65 - ACTIVE_BASE) as usize].set_rh(LETTER);
self.eqtb[(MATH_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(((k + 28672) + 256) + 0);
self.eqtb[(((MATH_CODE_BASE + k) + 97) - 65 - ACTIVE_BASE) as usize].set_rh(((((k + 97) - 65) + 28672) + 256) + 0);
self.eqtb[(LC_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh((k + 97) - 65);
self.eqtb[(((LC_CODE_BASE + k) + 97) - 65 - ACTIVE_BASE) as usize].set_rh((k + 97) - 65);
self.eqtb[(UC_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(k);
self.eqtb[(((UC_CODE_BASE + k) + 97) - 65 - ACTIVE_BASE) as usize].set_rh(k);
self.eqtb[(SF_CODE_BASE + k - ACTIVE_BASE) as usize].set_rh(999);
}
for t234 in INT_BASE..=DEL_CODE_BASE - 1 { k = t234;
self.eqtb[(k - ACTIVE_BASE) as usize].set_int(0);
}
self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].set_int(1000);
self.eqtb[(INT_BASE + TOLERANCE_CODE - ACTIVE_BASE) as usize].set_int(10000);
self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].set_int(1);
self.eqtb[(INT_BASE + MAX_DEAD_CYCLES_CODE - ACTIVE_BASE) as usize].set_int(25);
self.eqtb[(INT_BASE + ESCAPE_CHAR_CODE - ACTIVE_BASE) as usize].set_int(92);
self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].set_int(CARRIAGE_RETURN);
for t242 in 0..=255 { k = t242;
self.eqtb[(DEL_CODE_BASE + k - ACTIVE_BASE) as usize].set_int(-1);
}
self.eqtb[(DEL_CODE_BASE + 46 - ACTIVE_BASE) as usize].set_int(0);
for t245 in DIMEN_BASE..=EQTB_SIZE { k = t245;
self.eqtb[(k - ACTIVE_BASE) as usize].set_int(0);
}
self.hash_used = FROZEN_CONTROL_SEQUENCE;
self.cs_count = 0;
self.eqtb[(FROZEN_DONT_EXPAND - ACTIVE_BASE) as usize].set_b0(DONT_EXPAND);
self.hash[(FROZEN_DONT_EXPAND - HASH_BASE) as usize].set_rh(505);
self.font_ptr = FONT_BASE;
self.fmem_ptr = 7;
self.font_name[(FONT_BASE - FONT_BASE) as usize] = 812;
self.font_area[(FONT_BASE - FONT_BASE) as usize] = 339;
self.hyphen_char[(FONT_BASE - FONT_BASE) as usize] = 45;
self.skew_char[(FONT_BASE - FONT_BASE) as usize] = -1;
self.bchar_label[(FONT_BASE - FONT_BASE) as usize] = NON_ADDRESS;
self.font_bchar[(FONT_BASE - FONT_BASE) as usize] = 256 + MIN_QUARTERWORD;
self.font_false_bchar[(FONT_BASE - FONT_BASE) as usize] = 256 + MIN_QUARTERWORD;
self.font_bc[(FONT_BASE - FONT_BASE) as usize] = (1) as u8;
self.font_ec[(FONT_BASE - FONT_BASE) as usize] = (0) as u8;
self.font_size[(FONT_BASE - FONT_BASE) as usize] = 0;
self.font_dsize[(FONT_BASE - FONT_BASE) as usize] = 0;
self.char_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.width_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.height_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.depth_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.italic_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.lig_kern_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.kern_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.exten_base[(FONT_BASE - FONT_BASE) as usize] = 0;
self.font_glue[(FONT_BASE - FONT_BASE) as usize] = 0;
self.font_params[(FONT_BASE - FONT_BASE) as usize] = 7;
self.param_base[(FONT_BASE - FONT_BASE) as usize] = -1;
for t271 in 0..=6 { k = t271;
self.font_info[k as usize].set_int(0);
}
for t273 in -self.size.trie_op_size..=self.size.trie_op_size { k = t273;
self.trie_op_hash[(k - (-self.size.trie_op_size)) as usize] = 0;
}
for t275 in 0..=255 { k = t275;
self.trie_used[k as usize] = MIN_QUARTERWORD;
}
self.trie_op_ptr = 0;
self.trie_not_ready = true;
self.trie_l[0] = 0;
self.trie_c[0] = (0) as u8;
self.trie_ptr = 0;
self.hash[(FROZEN_PROTECTION - HASH_BASE) as usize].set_rh(1206);
self.format_ident = 1271;
self.hash[(END_WRITE - HASH_BASE) as usize].set_rh(1305);
self.eqtb[(END_WRITE - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
self.eqtb[(END_WRITE - ACTIVE_BASE) as usize].set_b0(OUTER_CALL);
self.eqtb[(END_WRITE - ACTIVE_BASE) as usize].set_rh(0);
self.etex_mode = 0;
self.max_reg_num = 255;
self.max_reg_help_line = 697;
for t284 in INT_VAL..=TOK_VAL { i = t284;
self.sa_root[(i - INT_VAL) as usize] = 0;
}
self.trie_r[0] = 0;
self.hyph_start = 0;
}

pub fn print_ln(&mut self) {
match self.selector {
19 => { // term_and_log
self.write_byte(Stream::TermOut, b'\n');
self.write_byte(Stream::LogFile, b'\n');
self.term_offset = 0;
self.file_offset = 0;
}
18 => { // log_only
self.write_byte(Stream::LogFile, b'\n');
self.file_offset = 0;
}
17 => { // term_only
self.write_byte(Stream::TermOut, b'\n');
self.term_offset = 0;
}
16 | 20 | 21 => { // no_print, pseudo, new_string
}
_ => {
self.write_byte(Stream::WriteFile(self.selector), b'\n');
}
}
}

pub fn print_char(&mut self, mut s: i32) {
'exit_on1: {
if s == self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() {
if self.selector < PSEUDO {
self.print_ln();
break 'exit_on1;
}
}
match self.selector {
19 => { // term_and_log
self.write_byte(Stream::TermOut, self.xchr[s as usize]);
self.write_byte(Stream::LogFile, self.xchr[s as usize]);
self.term_offset = self.term_offset + 1;
self.file_offset = self.file_offset + 1;
if self.term_offset == self.size.max_print_line {
self.write_byte(Stream::TermOut, b'\n');
self.term_offset = 0;
}
if self.file_offset == self.size.max_print_line {
self.write_byte(Stream::LogFile, b'\n');
self.file_offset = 0;
}
}
18 => { // log_only
self.write_byte(Stream::LogFile, self.xchr[s as usize]);
self.file_offset = self.file_offset + 1;
if self.file_offset == self.size.max_print_line {
self.print_ln();
}
}
17 => { // term_only
self.write_byte(Stream::TermOut, self.xchr[s as usize]);
self.term_offset = self.term_offset + 1;
if self.term_offset == self.size.max_print_line {
self.print_ln();
}
}
16 => { // no_print
}
20 => { // pseudo
if self.tally < self.trick_count {
let t2 = (self.tally % self.size.error_line) as usize;
let t3 = (s) as u8;
self.trick_buf[t2] = t3;
}
}
21 => { // new_string
if self.pool_ptr < self.size.pool_size {
let t4 = self.pool_ptr as usize;
let t5 = (s) as u8;
self.str_pool[t4] = t5;
self.pool_ptr = self.pool_ptr + 1;
}
}
_ => {
self.write_byte(Stream::WriteFile(self.selector), self.xchr[s as usize]);
}
}
self.tally = self.tally + 1;
}
}

pub fn print(&mut self, mut s: i32) {
let mut j: i32 = Default::default();
let mut nl: i32 = Default::default();
'exit_on1: {
if s >= self.str_ptr {
s = 260;
} else {
if s < 256 {
if s < 0 {
s = 260;
} else {
if self.selector > PSEUDO {
self.print_char(s);
break 'exit_on1;
}
if s == self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() {
if self.selector < PSEUDO {
self.print_ln();
break 'exit_on1;
}
}
nl = self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int();
self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].set_int(-1);
j = self.str_start[s as usize];
while j < self.str_start[(s + 1) as usize] {
self.print_char(i32::from(self.str_pool[j as usize]));
j = j + 1;
}
self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].set_int(nl);
break 'exit_on1;
}
}
}
j = self.str_start[s as usize];
while j < self.str_start[(s + 1) as usize] {
self.print_char(i32::from(self.str_pool[j as usize]));
j = j + 1;
}
}
}

pub fn slow_print(&mut self, mut s: i32) {
let mut j: i32 = Default::default();
if (s >= self.str_ptr) || (s < 256) {
self.print(s);
} else {
j = self.str_start[s as usize];
while j < self.str_start[(s + 1) as usize] {
self.print(i32::from(self.str_pool[j as usize]));
j = j + 1;
}
}
}

pub fn print_nl(&mut self, mut s: i32) {
if ((self.term_offset > 0) && (self.selector & 1 != 0)) || ((self.file_offset > 0) && (self.selector >= LOG_ONLY)) {
self.print_ln();
}
self.print(s);
}

pub fn print_esc(&mut self, mut s: i32) {
let mut c: i32 = Default::default();
c = self.eqtb[(INT_BASE + ESCAPE_CHAR_CODE - ACTIVE_BASE) as usize].int();
if c >= 0 {
if c < 256 {
self.print(c);
}
}
self.slow_print(s);
}

pub fn print_the_digs(&mut self, mut k: i32) {
while k > 0 {
k = k - 1;
if self.dig[k as usize] < 10 {
self.print_char(48 + self.dig[k as usize]);
} else {
self.print_char((65 - 10) + self.dig[k as usize]);
}
}
}

pub fn print_int(&mut self, mut n: i32) {
let mut k: i32 = Default::default();
let mut m: i32 = Default::default();
k = 0;
if n < 0 {
self.print_char(45);
if n > (-100000000) {
n = -n;
} else {
m = (-1) - n;
n = m / 10;
m = (m % 10) + 1;
k = 1;
if m < 10 {
self.dig[0] = m;
} else {
self.dig[0] = 0;
n = n + 1;
}
}
}
loop {
self.dig[k as usize] = n % 10;
n = n / 10;
k = k + 1;
if n == 0 { break; } }
self.print_the_digs(k);
}

pub fn print_cs(&mut self, mut p: i32) {
if p < HASH_BASE {
if p >= SINGLE_BASE {
if p == NULL_CS {
self.print_esc(507);
self.print_esc(508);
self.print_char(32);
} else {
self.print_esc(p - SINGLE_BASE);
if self.eqtb[((CAT_CODE_BASE + p) - SINGLE_BASE - ACTIVE_BASE) as usize].rh() == LETTER {
self.print_char(32);
}
}
} else {
if p < ACTIVE_BASE {
self.print_esc(509);
} else {
self.print(p - ACTIVE_BASE);
}
}
} else {
if p >= UNDEFINED_CONTROL_SEQUENCE {
self.print_esc(509);
} else {
if (self.hash[(p - HASH_BASE) as usize].rh() < 0) || (self.hash[(p - HASH_BASE) as usize].rh() >= self.str_ptr) {
self.print_esc(510);
} else {
self.print_esc(self.hash[(p - HASH_BASE) as usize].rh());
self.print_char(32);
}
}
}
}

pub fn sprint_cs(&mut self, mut p: i32) {
if p < HASH_BASE {
if p < SINGLE_BASE {
self.print(p - ACTIVE_BASE);
} else {
if p < NULL_CS {
self.print_esc(p - SINGLE_BASE);
} else {
self.print_esc(507);
self.print_esc(508);
}
}
} else {
self.print_esc(self.hash[(p - HASH_BASE) as usize].rh());
}
}

pub fn print_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
self.slow_print(a);
self.slow_print(n);
self.slow_print(e);
}

pub fn print_size(&mut self, mut s: i32) {
if s == TEXT_SIZE {
self.print_esc(417);
} else {
if s == SCRIPT_SIZE {
self.print_esc(418);
} else {
self.print_esc(419);
}
}
}

pub fn print_write_whatsit(&mut self, mut s: i32, mut p: i32) {
self.print_esc(s);
if self.mem[(p + 1) as usize].lh() < 16 {
self.print_int(self.mem[(p + 1) as usize].lh());
} else {
if self.mem[(p + 1) as usize].lh() == 16 {
self.print_char(42);
} else {
self.print_char(45);
}
}
}

pub fn print_sa_num(&mut self, mut q: i32) {
let mut n: i32 = Default::default();
if self.mem[q as usize].b0() < DIMEN_VAL_LIMIT {
n = self.mem[(q + 1) as usize].rh();
} else {
n = self.mem[q as usize].b0() % 16;
q = self.mem[q as usize].rh();
n = n + (16 * self.mem[q as usize].b0());
q = self.mem[q as usize].rh();
n = n + (256 * (self.mem[q as usize].b0() + (16 * self.mem[self.mem[q as usize].rh() as usize].b0())));
}
self.print_int(n);
}

pub fn normalize_selector(&mut self) {
if self.log_opened {
self.selector = TERM_AND_LOG;
} else {
self.selector = TERM_ONLY;
}
if self.job_name == 0 {
self.open_log_file();
}
if self.interaction == BATCH_MODE {
self.selector = self.selector - 1;
}
}

pub fn get_token(&mut self) {
self.no_new_control_sequence = false;
self.get_next();
self.no_new_control_sequence = true;
if self.cur_cs == 0 {
self.cur_tok = (self.cur_cmd * 256) + self.cur_chr;
} else {
self.cur_tok = 4095 + self.cur_cs;
}
}

pub fn term_input(&mut self) {
let mut k: i32 = Default::default();
self.flush_terminal();
if !self.input_ln(Stream::TermIn, true) {
self.fatal_error(262);
}
self.term_offset = 0;
self.selector = self.selector - 1;
if self.last != self.first {
for t1 in self.first..=self.last - 1 { k = t1;
self.print(i32::from(self.buffer[k as usize]));
}
}
self.print_ln();
self.selector = self.selector + 1;
}

pub fn show_context(&mut self) {
let mut old_setting: i32 = Default::default();
let mut nn: i32 = Default::default();
let mut bottom_line: bool = Default::default();
let mut i: i32 = Default::default();
let mut j: i32 = Default::default();
let mut l: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
self.base_ptr = self.input_ptr;
let t2 = self.base_ptr as usize;
let t3 = self.cur_input;
self.input_stack[t2] = t3;
nn = -1;
bottom_line = false;
'done_on1: {
loop {
self.cur_input = self.input_stack[self.base_ptr as usize];
if self.cur_input.state_field != TOKEN_LIST {
if (self.cur_input.name_field > 19) || (self.base_ptr == 0) {
bottom_line = true;
}
}
if ((self.base_ptr == self.input_ptr) || bottom_line) || (nn < self.eqtb[(INT_BASE + ERROR_CONTEXT_LINES_CODE - ACTIVE_BASE) as usize].int()) {
if (((self.base_ptr == self.input_ptr) || (self.cur_input.state_field != TOKEN_LIST)) || (self.cur_input.index_field != BACKED_UP)) || (self.cur_input.loc_field != 0) {
self.tally = 0;
old_setting = self.selector;
if self.cur_input.state_field != TOKEN_LIST {
if self.cur_input.name_field <= 17 {
if self.cur_input.name_field == 0 {
if self.base_ptr == 0 {
self.print_nl(582);
} else {
self.print_nl(583);
}
} else {
self.print_nl(584);
if self.cur_input.name_field == 17 {
self.print_char(42);
} else {
self.print_int(self.cur_input.name_field - 1);
}
self.print_char(62);
}
} else {
self.print_nl(585);
if self.cur_input.index_field == self.in_open {
self.print_int(self.line);
} else {
self.print_int(self.line_stack[(self.cur_input.index_field + 1 - 1) as usize]);
}
}
self.print_char(32);
l = self.tally;
self.tally = 0;
self.selector = PSEUDO;
self.trick_count = 1000000;
if i32::from(self.buffer[self.cur_input.limit_field as usize]) == self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() {
j = self.cur_input.limit_field;
} else {
j = self.cur_input.limit_field + 1;
}
if j > 0 {
for t4 in self.cur_input.start_field..=j - 1 { i = t4;
if i == self.cur_input.loc_field {
self.first_count = self.tally;
self.trick_count = ((self.tally + 1) + self.size.error_line) - self.size.half_error_line;
if self.trick_count < self.size.error_line {
self.trick_count = self.size.error_line;
}
}
self.print(i32::from(self.buffer[i as usize]));
}
}
} else {
match self.cur_input.index_field {
0 => { // parameter
self.print_nl(586);
}
1 | 2 => { // u_template, v_template
self.print_nl(587);
}
3 => { // backed_up
if self.cur_input.loc_field == 0 {
self.print_nl(588);
} else {
self.print_nl(589);
}
}
4 => { // inserted
self.print_nl(590);
}
5 => { // macro
self.print_ln();
self.print_cs(self.cur_input.name_field);
}
6 => { // output_text
self.print_nl(591);
}
7 => { // every_par_text
self.print_nl(592);
}
8 => { // every_math_text
self.print_nl(593);
}
9 => { // every_display_text
self.print_nl(594);
}
10 => { // every_hbox_text
self.print_nl(595);
}
11 => { // every_vbox_text
self.print_nl(596);
}
12 => { // every_job_text
self.print_nl(597);
}
13 => { // every_cr_text
self.print_nl(598);
}
14 => { // mark_text
self.print_nl(599);
}
15 => { // every_eof_text
self.print_nl(600);
}
20 => { // write_text
self.print_nl(601);
}
_ => {
self.print_nl(63);
}
}
l = self.tally;
self.tally = 0;
self.selector = PSEUDO;
self.trick_count = 1000000;
if self.cur_input.index_field < MACRO {
self.show_token_list(self.cur_input.start_field, self.cur_input.loc_field, 100000);
} else {
self.show_token_list(self.mem[self.cur_input.start_field as usize].rh(), self.cur_input.loc_field, 100000);
}
}
self.selector = old_setting;
if self.trick_count == 1000000 {
self.first_count = self.tally;
self.trick_count = ((self.tally + 1) + self.size.error_line) - self.size.half_error_line;
if self.trick_count < self.size.error_line {
self.trick_count = self.size.error_line;
}
}
if self.tally < self.trick_count {
m = self.tally - self.first_count;
} else {
m = self.trick_count - self.first_count;
}
if (l + self.first_count) <= self.size.half_error_line {
p = 0;
n = l + self.first_count;
} else {
self.print(278);
p = ((l + self.first_count) - self.size.half_error_line) + 3;
n = self.size.half_error_line;
}
for t5 in p..=self.first_count - 1 { q = t5;
self.print_char(i32::from(self.trick_buf[(q % self.size.error_line) as usize]));
}
self.print_ln();
for t6 in 1..=n { q = t6;
self.print_char(32);
}
if (m + n) <= self.size.error_line {
p = self.first_count + m;
} else {
p = self.first_count + ((self.size.error_line - n) - 3);
}
for t7 in self.first_count..=p - 1 { q = t7;
self.print_char(i32::from(self.trick_buf[(q % self.size.error_line) as usize]));
}
if (m + n) > self.size.error_line {
self.print(278);
}
nn = nn + 1;
}
} else {
if nn == self.eqtb[(INT_BASE + ERROR_CONTEXT_LINES_CODE - ACTIVE_BASE) as usize].int() {
self.print_nl(278);
nn = nn + 1;
}
}
if bottom_line {
break 'done_on1;
}
self.base_ptr = self.base_ptr - 1;
}
}
self.cur_input = self.input_stack[self.input_ptr as usize];
}

pub fn begin_file_reading(&mut self) {
if self.in_open == self.size.max_in_open {
self.overflow(605, self.size.max_in_open);
}
if self.first == self.size.buf_size {
self.overflow(257, self.size.buf_size);
}
self.in_open = self.in_open + 1;
if self.input_ptr > self.max_in_stack {
self.max_in_stack = self.input_ptr;
if self.input_ptr == self.size.stack_size {
self.overflow(602, self.size.stack_size);
}
}
let t1 = self.input_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
self.input_ptr = self.input_ptr + 1;
self.cur_input.index_field = self.in_open;
let t3 = (self.cur_input.index_field - 1) as usize;
self.eof_seen[t3] = false;
let t4 = self.cur_input.index_field as usize;
let t5 = self.cur_boundary;
self.grp_stack[t4] = t5;
let t6 = self.cur_input.index_field as usize;
let t7 = self.cond_ptr;
self.if_stack[t6] = t7;
let t8 = (self.cur_input.index_field - 1) as usize;
let t9 = self.line;
self.line_stack[t8] = t9;
self.cur_input.start_field = self.first;
self.cur_input.state_field = MID_LINE;
self.cur_input.name_field = 0;
}

pub fn open_log_file(&mut self) {
let mut old_setting: i32 = Default::default();
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
let mut months: Vec<u8> = zeros::<u8>((36) - (1) + 1);
old_setting = self.selector;
if self.job_name == 0 {
self.job_name = 807;
}
self.pack_job_name(808);
while !self.a_open_out(Stream::LogFile) {
self.selector = TERM_ONLY;
self.prompt_file_name(810, 808);
}
self.log_name = self.a_make_name_string(Stream::LogFile);
self.selector = LOG_ONLY;
self.log_opened = true;
self.write_text(Stream::LogFile, "This is e-TeX, Version 3.141592653");
self.write_text(Stream::LogFile, "-2.6");
self.slow_print(self.format_ident);
self.print(811);
self.print_int(self.sys_day);
self.print_char(32);
months = b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC".to_vec();
for t1 in (3 * self.sys_month) - 2..=3 * self.sys_month { k = t1;
self.write_byte(Stream::LogFile, months[(k - 1) as usize]);
}
self.print_char(32);
self.print_int(self.sys_year);
self.print_char(32);
self.print_two(self.sys_time / 60);
self.print_char(58);
self.print_two(self.sys_time % 60);
if self.etex_mode == 1 {
self.write_byte(Stream::LogFile, b'\n');
self.write_text(Stream::LogFile, "entering extended mode");
}
let t2 = self.input_ptr as usize;
let t3 = self.cur_input;
self.input_stack[t2] = t3;
self.print_nl(809);
l = self.input_stack[0].limit_field;
if i32::from(self.buffer[l as usize]) == self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() {
l = l - 1;
}
for t4 in 1..=l { k = t4;
self.print(i32::from(self.buffer[k as usize]));
}
self.print_ln();
self.selector = old_setting + 2;
}

pub fn close_files_and_terminate(&mut self) {
let mut k: i32 = Default::default();
for t1 in 0..=15 { k = t1;
if self.write_open[k as usize] {
self.a_close(Stream::WriteFile(k));
}
}
self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].set_int(-1);
if self.eqtb[(INT_BASE + TRACING_STATS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.log_opened {
self.write_byte(Stream::LogFile, 32);
self.write_byte(Stream::LogFile, b'\n');
self.write_text(Stream::LogFile, "Here is how much of TeX's memory");
self.write_text(Stream::LogFile, " you used:");
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.str_ptr - self.init_str_ptr);
self.write_text(Stream::LogFile, " string");
if self.str_ptr != (self.init_str_ptr + 1) {
self.write_byte(Stream::LogFile, 115);
}
self.write_text(Stream::LogFile, " out of ");
self.write_int(Stream::LogFile, self.size.max_strings - self.init_str_ptr);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.pool_ptr - self.init_pool_ptr);
self.write_text(Stream::LogFile, " string characters out of ");
self.write_int(Stream::LogFile, self.size.pool_size - self.init_pool_ptr);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, (((self.lo_mem_max - self.size.mem_min) + self.mem_end) - self.hi_mem_min) + 2);
self.write_text(Stream::LogFile, " words of memory out of ");
self.write_int(Stream::LogFile, (self.mem_end + 1) - self.size.mem_min);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.cs_count);
self.write_text(Stream::LogFile, " multiletter control sequences out of ");
self.write_int(Stream::LogFile, HASH_SIZE);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.fmem_ptr);
self.write_text(Stream::LogFile, " words of font info for ");
self.write_int(Stream::LogFile, self.font_ptr - FONT_BASE);
self.write_text(Stream::LogFile, " font");
if self.font_ptr != (FONT_BASE + 1) {
self.write_byte(Stream::LogFile, 115);
}
self.write_text(Stream::LogFile, ", out of ");
self.write_int(Stream::LogFile, self.size.font_mem_size);
self.write_text(Stream::LogFile, " for ");
self.write_int(Stream::LogFile, self.size.font_max - FONT_BASE);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.hyph_count);
self.write_text(Stream::LogFile, " hyphenation exception");
if self.hyph_count != 1 {
self.write_byte(Stream::LogFile, 115);
}
self.write_text(Stream::LogFile, " out of ");
self.write_int(Stream::LogFile, HYPH_SIZE);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.max_in_stack);
self.write_text(Stream::LogFile, "i,");
self.write_int(Stream::LogFile, self.max_nest_stack);
self.write_text(Stream::LogFile, "n,");
self.write_int(Stream::LogFile, self.max_param_stack);
self.write_text(Stream::LogFile, "p,");
self.write_int(Stream::LogFile, self.max_buf_stack + 1);
self.write_text(Stream::LogFile, "b,");
self.write_int(Stream::LogFile, self.max_save_stack + 6);
self.write_text(Stream::LogFile, "s stack positions out of ");
self.write_int(Stream::LogFile, self.size.stack_size);
self.write_text(Stream::LogFile, "i,");
self.write_int(Stream::LogFile, self.size.nest_size);
self.write_text(Stream::LogFile, "n,");
self.write_int(Stream::LogFile, self.size.param_size);
self.write_text(Stream::LogFile, "p,");
self.write_int(Stream::LogFile, self.size.buf_size);
self.write_text(Stream::LogFile, "b,");
self.write_int(Stream::LogFile, self.size.save_size);
self.write_byte(Stream::LogFile, 115);
self.write_byte(Stream::LogFile, b'\n');
}
}
if self.ltx_on {
self.ltx_finish();
} else {
while self.cur_s > (-1) {
if self.cur_s > 0 {
let t3 = self.dvi_ptr as usize;
let t4 = (POP) as u8;
self.dvi_buf[t3] = t4;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
} else {
let t5 = self.dvi_ptr as usize;
let t6 = (EOP) as u8;
self.dvi_buf[t5] = t6;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.total_pages = self.total_pages + 1;
}
self.cur_s = self.cur_s - 1;
}
if self.total_pages == 0 {
self.print_nl(848);
} else {
let t7 = self.dvi_ptr as usize;
let t8 = (POST) as u8;
self.dvi_buf[t7] = t8;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(self.last_bop);
self.last_bop = (self.dvi_offset + self.dvi_ptr) - 5;
self.dvi_four(25400000);
self.dvi_four(473628672);
self.prepare_mag();
self.dvi_four(self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int());
self.dvi_four(self.max_v);
self.dvi_four(self.max_h);
let t9 = self.dvi_ptr as usize;
let t10 = (self.max_push / 256) as u8;
self.dvi_buf[t9] = t10;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t11 = self.dvi_ptr as usize;
let t12 = (self.max_push % 256) as u8;
self.dvi_buf[t11] = t12;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t13 = self.dvi_ptr as usize;
let t14 = ((self.total_pages / 256) % 256) as u8;
self.dvi_buf[t13] = t14;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t15 = self.dvi_ptr as usize;
let t16 = (self.total_pages % 256) as u8;
self.dvi_buf[t15] = t16;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
while self.font_ptr > FONT_BASE {
if self.font_used[(self.font_ptr - FONT_BASE) as usize] {
self.dvi_font_def(self.font_ptr);
}
self.font_ptr = self.font_ptr - 1;
}
let t17 = self.dvi_ptr as usize;
let t18 = (POST_POST) as u8;
self.dvi_buf[t17] = t18;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(self.last_bop);
let t19 = self.dvi_ptr as usize;
let t20 = (ID_BYTE) as u8;
self.dvi_buf[t19] = t20;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
k = 4 + ((self.size.dvi_buf_size - self.dvi_ptr) % 4);
while k > 0 {
let t21 = self.dvi_ptr as usize;
let t22 = (223) as u8;
self.dvi_buf[t21] = t22;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
k = k - 1;
}
if self.dvi_limit == self.half_buf {
self.write_dvi(self.half_buf, self.size.dvi_buf_size - 1);
}
if self.dvi_ptr > 0 {
self.write_dvi(0, self.dvi_ptr - 1);
}
self.print_nl(849);
self.slow_print(self.output_file_name);
self.print(287);
self.print_int(self.total_pages);
self.print(850);
if self.total_pages != 1 {
self.print_char(115);
}
self.print(851);
self.print_int(self.dvi_offset + self.dvi_ptr);
self.print(852);
self.b_close(Stream::DviFile);
}
}
if self.log_opened {
self.write_byte(Stream::LogFile, b'\n');
self.a_close(Stream::LogFile);
self.selector = self.selector - 2;
if self.selector == TERM_ONLY {
self.print_nl(1289);
self.slow_print(self.log_name);
self.print_char(46);
}
}
}

pub fn clear_for_error_prompt(&mut self) {
while (((self.cur_input.state_field != TOKEN_LIST) && (self.cur_input.name_field == 0)) && (self.input_ptr > 0)) && (self.cur_input.loc_field > self.cur_input.limit_field) {
self.end_file_reading();
}
self.print_ln();
}

pub fn give_err_help(&mut self) {
self.token_show(self.eqtb[(ERR_HELP_LOC - ACTIVE_BASE) as usize].rh());
}

pub fn jump_out(&mut self) {
self.leave(); // to end_of_tex
}

pub fn error(&mut self) {
let mut c: i32 = Default::default();
let mut s1: i32 = Default::default();
let mut s2: i32 = Default::default();
let mut s3: i32 = Default::default();
let mut s4: i32 = Default::default();
if self.history < ERROR_MESSAGE_ISSUED {
self.history = ERROR_MESSAGE_ISSUED;
}
self.print_char(46);
self.show_context();
'exit_on1: {
if self.interaction == ERROR_STOP_MODE {
loop {
'continue_again2: loop {
if self.interaction != ERROR_STOP_MODE {
break 'exit_on1;
}
self.clear_for_error_prompt();
self.print(265);
self.term_input();
if self.last == self.first {
break 'exit_on1;
}
c = i32::from(self.buffer[self.first as usize]);
if c >= 97 {
c = (c + 65) - 97;
}
match c {
48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => { // 48, 49, 50, 51, 52, 53, 54, 55, 56, 57
if self.deletions_allowed {
s1 = self.cur_tok;
s2 = self.cur_cmd;
s3 = self.cur_chr;
s4 = self.align_state;
self.align_state = 1000000;
self.ok_to_interrupt = false;
if ((self.last > (self.first + 1)) && (i32::from(self.buffer[(self.first + 1) as usize]) >= 48)) && (i32::from(self.buffer[(self.first + 1) as usize]) <= 57) {
c = ((c * 10) + i32::from(self.buffer[(self.first + 1) as usize])) - (48 * 11);
} else {
c = c - 48;
}
while c > 0 {
self.get_token();
c = c - 1;
}
self.cur_tok = s1;
self.cur_cmd = s2;
self.cur_chr = s3;
self.align_state = s4;
self.ok_to_interrupt = true;
self.help_ptr = 2;
self.help_line[1] = 280;
self.help_line[0] = 281;
self.show_context();
continue 'continue_again2;
}
}
69 => { // 69
if self.base_ptr > 0 {
if self.input_stack[self.base_ptr as usize].name_field >= 256 {
self.print_nl(266);
self.slow_print(self.input_stack[self.base_ptr as usize].name_field);
self.print(267);
self.print_int(self.line);
self.interaction = SCROLL_MODE;
self.jump_out();
}
}
}
72 => { // 72
if self.use_err_help {
self.give_err_help();
self.use_err_help = false;
} else {
if self.help_ptr == 0 {
self.help_ptr = 2;
self.help_line[1] = 282;
self.help_line[0] = 283;
}
loop {
self.help_ptr = self.help_ptr - 1;
self.print(self.help_line[self.help_ptr as usize]);
self.print_ln();
if self.help_ptr == 0 { break; } }
}
self.help_ptr = 4;
self.help_line[3] = 284;
self.help_line[2] = 283;
self.help_line[1] = 285;
self.help_line[0] = 286;
continue 'continue_again2;
}
73 => { // 73
self.begin_file_reading();
if self.last > (self.first + 1) {
self.cur_input.loc_field = self.first + 1;
let t11 = self.first as usize;
let t12 = (32) as u8;
self.buffer[t11] = t12;
} else {
self.print(279);
self.term_input();
self.cur_input.loc_field = self.first;
}
self.first = self.last;
self.cur_input.limit_field = self.last - 1;
break 'exit_on1;
}
81 | 82 | 83 => { // 81, 82, 83
self.error_count = 0;
self.interaction = (BATCH_MODE + c) - 81;
self.print(274);
match c {
81 => { // 81
self.print_esc(275);
self.selector = self.selector - 1;
}
82 => { // 82
self.print_esc(276);
}
83 => { // 83
self.print_esc(277);
}
_ => {
}
}
self.print(278);
self.print_ln();
self.flush_terminal();
break 'exit_on1;
}
88 => { // 88
self.interaction = SCROLL_MODE;
self.jump_out();
}
_ => {
}
}
break; }
self.print(268);
self.print_nl(269);
self.print_nl(270);
if self.base_ptr > 0 {
if self.input_stack[self.base_ptr as usize].name_field >= 256 {
self.print(271);
}
}
if self.deletions_allowed {
self.print_nl(272);
}
self.print_nl(273);
}
}
self.error_count = self.error_count + 1;
if self.error_count == 100 {
self.print_nl(264);
self.history = FATAL_ERROR_STOP;
self.jump_out();
}
if self.interaction > BATCH_MODE {
self.selector = self.selector - 1;
}
if self.use_err_help {
self.print_ln();
self.give_err_help();
} else {
while self.help_ptr > 0 {
self.help_ptr = self.help_ptr - 1;
self.print_nl(self.help_line[self.help_ptr as usize]);
}
}
self.print_ln();
if self.interaction > BATCH_MODE {
self.selector = self.selector + 1;
}
self.print_ln();
}
}

pub fn fatal_error(&mut self, mut s: i32) {
self.normalize_selector();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(288);
self.help_ptr = 1;
self.help_line[0] = s;
if self.interaction == ERROR_STOP_MODE {
self.interaction = SCROLL_MODE;
}
if self.log_opened {
self.error();
}
self.history = FATAL_ERROR_STOP;
self.jump_out();
}

pub fn overflow(&mut self, mut s: i32, mut n: i32) {
self.normalize_selector();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(289);
self.print(s);
self.print_char(61);
self.print_int(n);
self.print_char(93);
self.help_ptr = 2;
self.help_line[1] = 290;
self.help_line[0] = 291;
if self.interaction == ERROR_STOP_MODE {
self.interaction = SCROLL_MODE;
}
if self.log_opened {
self.error();
}
self.history = FATAL_ERROR_STOP;
self.jump_out();
}

pub fn confusion(&mut self, mut s: i32) {
self.normalize_selector();
if self.history < ERROR_MESSAGE_ISSUED {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(292);
self.print(s);
self.print_char(41);
self.help_ptr = 1;
self.help_line[0] = 293;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(294);
self.help_ptr = 2;
self.help_line[1] = 295;
self.help_line[0] = 296;
}
if self.interaction == ERROR_STOP_MODE {
self.interaction = SCROLL_MODE;
}
if self.log_opened {
self.error();
}
self.history = FATAL_ERROR_STOP;
self.jump_out();
}

pub fn init_terminal(&mut self) -> bool {
let mut result: bool = Default::default();
'exit_on1: {
loop {
self.write_text(Stream::TermOut, "**");
self.flush_terminal();
if !self.input_ln(Stream::TermIn, true) {
self.write_byte(Stream::TermOut, b'\n');
self.write_text(Stream::TermOut, "! End of file on the terminal... why?");
result = false;
break 'exit_on1;
}
self.cur_input.loc_field = self.first;
while (self.cur_input.loc_field < self.last) && (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 32) {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
if self.cur_input.loc_field < self.last {
result = true;
break 'exit_on1;
}
self.write_text(Stream::TermOut, "Please type the name of your input file.");
self.write_byte(Stream::TermOut, b'\n');
}
}
result }

pub fn make_string(&mut self) -> i32 {
let mut result: i32 = Default::default();
if self.str_ptr == self.size.max_strings {
self.overflow(259, self.size.max_strings - self.init_str_ptr);
}
self.str_ptr = self.str_ptr + 1;
let t1 = self.str_ptr as usize;
let t2 = self.pool_ptr;
self.str_start[t1] = t2;
result = self.str_ptr - 1;
result }

pub fn str_eq_buf(&mut self, mut s: i32, mut k: i32) -> bool {
let mut result: bool = Default::default();
let mut j: i32 = Default::default();
let mut result: bool = Default::default();
j = self.str_start[s as usize];
'not_found_on1: {
while j < self.str_start[(s + 1) as usize] {
if self.str_pool[j as usize] != self.buffer[k as usize] {
result = false;
break 'not_found_on1;
}
j = j + 1;
k = k + 1;
}
result = true;
}
result = result;
result }

pub fn str_eq_str(&mut self, mut s: i32, mut t: i32) -> bool {
let mut result: bool = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut result: bool = Default::default();
result = false;
'not_found_on1: {
if (self.str_start[(s + 1) as usize] - self.str_start[s as usize]) != (self.str_start[(t + 1) as usize] - self.str_start[t as usize]) {
break 'not_found_on1;
}
j = self.str_start[s as usize];
k = self.str_start[t as usize];
while j < self.str_start[(s + 1) as usize] {
if self.str_pool[j as usize] != self.str_pool[k as usize] {
break 'not_found_on1;
}
j = j + 1;
k = k + 1;
}
result = true;
}
result = result;
result }

pub fn get_strings_started(&mut self) -> bool {
let mut result: bool = Default::default();
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
let mut m: u8 = Default::default();
let mut n: u8 = Default::default();
let mut g: i32 = Default::default();
let mut a: i32 = Default::default();
let mut c: bool = Default::default();
self.pool_ptr = 0;
self.str_ptr = 0;
self.str_start[0] = 0;
for t3 in 0..=255 { k = t3;
if ((k < 32) || (k > 126)) && (!(self.ltx_on && (((k >= 128) || (k == 9)) || (k == 11)))) {
let t4 = self.pool_ptr as usize;
let t5 = (94) as u8;
self.str_pool[t4] = t5;
self.pool_ptr = self.pool_ptr + 1;
let t6 = self.pool_ptr as usize;
let t7 = (94) as u8;
self.str_pool[t6] = t7;
self.pool_ptr = self.pool_ptr + 1;
if k < 64 {
let t8 = self.pool_ptr as usize;
let t9 = (k + 64) as u8;
self.str_pool[t8] = t9;
self.pool_ptr = self.pool_ptr + 1;
} else {
if k < 128 {
let t10 = self.pool_ptr as usize;
let t11 = (k - 64) as u8;
self.str_pool[t10] = t11;
self.pool_ptr = self.pool_ptr + 1;
} else {
l = k / 16;
if l < 10 {
let t12 = self.pool_ptr as usize;
let t13 = (l + 48) as u8;
self.str_pool[t12] = t13;
self.pool_ptr = self.pool_ptr + 1;
} else {
let t14 = self.pool_ptr as usize;
let t15 = ((l - 10) + 97) as u8;
self.str_pool[t14] = t15;
self.pool_ptr = self.pool_ptr + 1;
}
l = k % 16;
if l < 10 {
let t16 = self.pool_ptr as usize;
let t17 = (l + 48) as u8;
self.str_pool[t16] = t17;
self.pool_ptr = self.pool_ptr + 1;
} else {
let t18 = self.pool_ptr as usize;
let t19 = ((l - 10) + 97) as u8;
self.str_pool[t18] = t19;
self.pool_ptr = self.pool_ptr + 1;
}
}
}
} else {
let t20 = self.pool_ptr as usize;
let t21 = (k) as u8;
self.str_pool[t20] = t21;
self.pool_ptr = self.pool_ptr + 1;
}
g = self.make_string();
}
self.load_strings();
result = true;
result }

pub fn print_two(&mut self, mut n: i32) {
n = n.abs() % 100;
self.print_char(48 + (n / 10));
self.print_char(48 + (n % 10));
}

pub fn print_hex(&mut self, mut n: i32) {
let mut k: i32 = Default::default();
k = 0;
self.print_char(34);
loop {
self.dig[k as usize] = n % 16;
n = n / 16;
k = k + 1;
if n == 0 { break; } }
self.print_the_digs(k);
}

pub fn print_roman_int(&mut self, mut n: i32) {
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
j = self.str_start[261];
v = 1000;
'exit_on1: {
loop {
while n >= v {
self.print_char(i32::from(self.str_pool[j as usize]));
n = n - v;
}
if n <= 0 {
break 'exit_on1;
}
k = j + 2;
u = v / (i32::from(self.str_pool[(k - 1) as usize]) - 48);
if i32::from(self.str_pool[(k - 1) as usize]) == 50 {
k = k + 2;
u = u / (i32::from(self.str_pool[(k - 1) as usize]) - 48);
}
if (n + u) >= v {
self.print_char(i32::from(self.str_pool[k as usize]));
n = n + u;
} else {
j = j + 2;
v = v / (i32::from(self.str_pool[(j - 1) as usize]) - 48);
}
}
}
}

pub fn print_current_string(&mut self) {
let mut j: i32 = Default::default();
j = self.str_start[self.str_ptr as usize];
while j < self.pool_ptr {
self.print_char(i32::from(self.str_pool[j as usize]));
j = j + 1;
}
}

pub fn int_error(&mut self, mut n: i32) {
self.print(287);
self.print_int(n);
self.print_char(41);
self.error();
}

pub fn pause_for_instructions(&mut self) {
if self.ok_to_interrupt {
self.interaction = ERROR_STOP_MODE;
if (self.selector == LOG_ONLY) || (self.selector == NO_PRINT) {
self.selector = self.selector + 1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(297);
self.help_ptr = 3;
self.help_line[2] = 298;
self.help_line[1] = 299;
self.help_line[0] = 300;
self.deletions_allowed = false;
self.error();
self.deletions_allowed = true;
self.interrupt = 0;
}
}

pub fn half(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
if (x & 1 != 0) {
result = (x + 1) / 2;
} else {
result = x / 2;
}
result }

pub fn round_decimals(&mut self, mut k: i32) -> i32 {
let mut result: i32 = Default::default();
let mut a: i32 = Default::default();
a = 0;
while k > 0 {
k = k - 1;
a = (a + (self.dig[k as usize] * 131072)) / 10;
}
result = (a + 1) / 2;
result }

pub fn print_scaled(&mut self, mut s: i32) {
let mut delta: i32 = Default::default();
if s < 0 {
self.print_char(45);
s = -s;
}
self.print_int(s / 65536);
self.print_char(46);
s = (10 * (s % 65536)) + 5;
delta = 10;
loop {
if delta > 65536 {
s = (s + 32768) - 50000;
}
self.print_char(48 + (s / 65536));
s = 10 * (s % 65536);
delta = delta * 10;
if s <= delta { break; } }
}

pub fn mult_and_add(&mut self, mut n: i32, mut x: i32, mut y: i32, mut max_answer: i32) -> i32 {
let mut result: i32 = Default::default();
if n < 0 {
x = -x;
n = -n;
}
if n == 0 {
result = y;
} else {
if (x <= ((max_answer - y) / n)) && ((-x) <= ((max_answer + y) / n)) {
result = (n * x) + y;
} else {
self.arith_error = true;
result = 0;
}
}
result }

pub fn x_over_n(&mut self, mut x: i32, mut n: i32) -> i32 {
let mut result: i32 = Default::default();
let mut negative: bool = Default::default();
negative = false;
if n == 0 {
self.arith_error = true;
result = 0;
self.remainder = x;
} else {
if n < 0 {
x = -x;
n = -n;
negative = true;
}
if x >= 0 {
result = x / n;
self.remainder = x % n;
} else {
result = -((-x) / n);
self.remainder = -((-x) % n);
}
}
if negative {
self.remainder = -self.remainder;
}
result }

pub fn xn_over_d(&mut self, mut x: i32, mut n: i32, mut d: i32) -> i32 {
let mut result: i32 = Default::default();
let mut positive: bool = Default::default();
let mut t: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
if x >= 0 {
positive = true;
} else {
x = -x;
positive = false;
}
t = (x % 32768) * n;
u = ((x / 32768) * n) + (t / 32768);
v = ((u % d) * 32768) + (t % 32768);
if (u / d) >= 32768 {
self.arith_error = true;
} else {
u = (32768 * (u / d)) + (v / d);
}
if positive {
result = u;
self.remainder = v % d;
} else {
result = -u;
self.remainder = -(v % d);
}
result }

pub fn badness(&mut self, mut t: i32, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
if t == 0 {
result = 0;
} else {
if s <= 0 {
result = INF_BAD;
} else {
if t <= 7230584 {
r = (t * 297) / s;
} else {
if s >= 1663497 {
r = t / (s / 297);
} else {
r = t;
}
}
if r > 1290 {
result = INF_BAD;
} else {
result = (((r * r) * r) + 131072) / 262144;
}
}
}
result }

pub fn show_token_list(&mut self, mut p: i32, mut q: i32, mut l: i32) {
let mut m: i32 = Default::default();
let mut c: i32 = Default::default();
let mut match_chr: i32 = Default::default();
let mut n: i32 = Default::default();
match_chr = 35;
n = 48;
self.tally = 0;
'exit_on1: {
while (p != 0) && (self.tally < l) {
if p == q {
self.first_count = self.tally;
self.trick_count = ((self.tally + 1) + self.size.error_line) - self.size.half_error_line;
if self.trick_count < self.size.error_line {
self.trick_count = self.size.error_line;
}
}
if (p < self.hi_mem_min) || (p > self.mem_end) {
self.print_esc(310);
break 'exit_on1;
}
if self.mem[p as usize].lh() >= 4095 {
self.print_cs(self.mem[p as usize].lh() - 4095);
} else {
m = self.mem[p as usize].lh() / 256;
c = self.mem[p as usize].lh() % 256;
if self.mem[p as usize].lh() < 0 {
self.print_esc(562);
} else {
match m {
1 | 2 | 3 | 4 | 7 | 8 | 10 | 11 | 12 => { // left_brace, right_brace, math_shift, tab_mark, sup_mark, sub_mark, spacer, letter, other_char
self.print(c);
}
6 => { // mac_param
self.print(c);
self.print(c);
}
5 => { // out_param
self.print(match_chr);
if c <= 9 {
self.print_char(c + 48);
} else {
self.print_char(33);
break 'exit_on1;
}
}
13 => { // match
match_chr = c;
self.print(c);
n = n + 1;
self.print_char(n);
if n > 57 {
break 'exit_on1;
}
}
14 => { // end_match
if c == 0 {
self.print(563);
}
}
_ => {
self.print_esc(562);
}
}
}
}
p = self.mem[p as usize].rh();
}
if p != 0 {
self.print_esc(413);
}
}
}

pub fn runaway(&mut self) {
let mut p: i32 = Default::default();
if self.scanner_status > SKIPPING {
self.print_nl(577);
match self.scanner_status {
2 => { // defining
self.print(578);
p = self.def_ref;
}
3 => { // matching
self.print(579);
p = self.size.mem_top - 3;
}
4 => { // aligning
self.print(580);
p = self.size.mem_top - 4;
}
5 => { // absorbing
self.print(581);
p = self.def_ref;
}
_ => {
}
}
self.print_char(63);
self.print_ln();
self.show_token_list(self.mem[p as usize].rh(), 0, self.size.error_line - 10);
}
}

pub fn get_avail(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.avail;
if p != 0 {
self.avail = self.mem[self.avail as usize].rh();
} else {
if self.mem_end < self.size.mem_max {
self.mem_end = self.mem_end + 1;
p = self.mem_end;
} else {
self.hi_mem_min = self.hi_mem_min - 1;
p = self.hi_mem_min;
if self.hi_mem_min <= self.lo_mem_max {
self.runaway();
self.overflow(301, (self.size.mem_max + 1) - self.size.mem_min);
}
}
}
self.mem[p as usize].set_rh(0);
self.dyn_used = self.dyn_used + 1;
result = p;
result }

pub fn flush_list(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
if p != 0 {
r = p;
loop {
q = r;
r = self.mem[r as usize].rh();
self.dyn_used = self.dyn_used - 1;
if r == 0 { break; } }
let t1 = q as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = p;
}
}

pub fn get_node(&mut self, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
'exit_on1: {
'found_on1: {
'restart_again1: loop {
p = self.rover;
loop {
q = p + self.mem[p as usize].lh();
while self.mem[q as usize].rh() == 268435455 {
t = self.mem[(q + 1) as usize].rh();
if q == self.rover {
self.rover = t;
}
let t2 = (t + 1) as usize;
let t3 = self.mem[(q + 1) as usize].lh();
self.mem[t2].set_lh(t3);
let t4 = (self.mem[(q + 1) as usize].lh() + 1) as usize;
self.mem[t4].set_rh(t);
q = q + self.mem[q as usize].lh();
}
r = q - s;
if r > (p + 1) {
self.mem[p as usize].set_lh(r - p);
self.rover = p;
break 'found_on1;
}
if r == p {
if self.mem[(p + 1) as usize].rh() != p {
self.rover = self.mem[(p + 1) as usize].rh();
t = self.mem[(p + 1) as usize].lh();
let t6 = (self.rover + 1) as usize;
self.mem[t6].set_lh(t);
let t7 = (t + 1) as usize;
let t8 = self.rover;
self.mem[t7].set_rh(t8);
break 'found_on1;
}
}
self.mem[p as usize].set_lh(q - p);
p = self.mem[(p + 1) as usize].rh();
if p == self.rover { break; } }
if s == 1073741824 {
result = 268435455;
break 'exit_on1;
}
if (self.lo_mem_max + 2) < self.hi_mem_min {
if (self.lo_mem_max + 2) <= (self.size.mem_bot + 268435455) {
if (self.hi_mem_min - self.lo_mem_max) >= 1998 {
t = self.lo_mem_max + 1000;
} else {
t = (self.lo_mem_max + 1) + ((self.hi_mem_min - self.lo_mem_max) / 2);
}
p = self.mem[(self.rover + 1) as usize].lh();
q = self.lo_mem_max;
self.mem[(p + 1) as usize].set_rh(q);
let t11 = (self.rover + 1) as usize;
self.mem[t11].set_lh(q);
if t > (self.size.mem_bot + 268435455) {
t = self.size.mem_bot + 268435455;
}
let t12 = (q + 1) as usize;
let t13 = self.rover;
self.mem[t12].set_rh(t13);
self.mem[(q + 1) as usize].set_lh(p);
self.mem[q as usize].set_rh(268435455);
let t16 = q as usize;
let t17 = t - self.lo_mem_max;
self.mem[t16].set_lh(t17);
self.lo_mem_max = t;
let t18 = self.lo_mem_max as usize;
self.mem[t18].set_rh(0);
let t19 = self.lo_mem_max as usize;
self.mem[t19].set_lh(0);
self.rover = q;
continue 'restart_again1;
}
}
break; }
self.overflow(301, (self.size.mem_max + 1) - self.size.mem_min);
}
self.mem[r as usize].set_rh(0);
self.var_used = self.var_used + s;
result = r;
}
result }

pub fn free_node(&mut self, mut p: i32, mut s: i32) {
let mut q: i32 = Default::default();
self.mem[p as usize].set_lh(s);
self.mem[p as usize].set_rh(268435455);
q = self.mem[(self.rover + 1) as usize].lh();
self.mem[(p + 1) as usize].set_lh(q);
let t4 = (p + 1) as usize;
let t5 = self.rover;
self.mem[t4].set_rh(t5);
let t6 = (self.rover + 1) as usize;
self.mem[t6].set_lh(p);
self.mem[(q + 1) as usize].set_rh(p);
self.var_used = self.var_used - s;
}

pub fn sort_avail(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut old_rover: i32 = Default::default();
p = self.get_node(1073741824);
p = self.mem[(self.rover + 1) as usize].rh();
let t1 = (self.rover + 1) as usize;
self.mem[t1].set_rh(268435455);
old_rover = self.rover;
while p != old_rover {
if p < self.rover {
q = p;
p = self.mem[(q + 1) as usize].rh();
let t2 = (q + 1) as usize;
let t3 = self.rover;
self.mem[t2].set_rh(t3);
self.rover = q;
} else {
q = self.rover;
while self.mem[(q + 1) as usize].rh() < p {
q = self.mem[(q + 1) as usize].rh();
}
r = self.mem[(p + 1) as usize].rh();
let t4 = (p + 1) as usize;
let t5 = self.mem[(q + 1) as usize].rh();
self.mem[t4].set_rh(t5);
self.mem[(q + 1) as usize].set_rh(p);
p = r;
}
}
p = self.rover;
while self.mem[(p + 1) as usize].rh() != 268435455 {
let t7 = (self.mem[(p + 1) as usize].rh() + 1) as usize;
self.mem[t7].set_lh(p);
p = self.mem[(p + 1) as usize].rh();
}
let t8 = (p + 1) as usize;
let t9 = self.rover;
self.mem[t8].set_rh(t9);
let t10 = (self.rover + 1) as usize;
self.mem[t10].set_lh(p);
}

pub fn new_null_box(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(BOX_NODE_SIZE);
self.mem[p as usize].set_b0(HLIST_NODE);
self.mem[p as usize].set_b1(MIN_QUARTERWORD);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(0);
self.mem[(p + DEPTH_OFFSET) as usize].set_int(0);
self.mem[(p + HEIGHT_OFFSET) as usize].set_int(0);
self.mem[(p + 4) as usize].set_int(0);
self.mem[(p + LIST_OFFSET) as usize].set_rh(0);
self.mem[(p + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(p + LIST_OFFSET) as usize].set_b1(NORMAL);
self.mem[(p + GLUE_OFFSET) as usize].set_gr(0.0);
result = p;
result }

pub fn new_rule(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(RULE_NODE_SIZE);
self.mem[p as usize].set_b0(RULE_NODE);
self.mem[p as usize].set_b1(0);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(-1073741824);
self.mem[(p + DEPTH_OFFSET) as usize].set_int(-1073741824);
self.mem[(p + HEIGHT_OFFSET) as usize].set_int(-1073741824);
result = p;
result }

pub fn new_ligature(&mut self, mut f: i32, mut c: i32, mut q: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(LIGATURE_NODE);
let t2 = (p + 1) as usize;
self.mem[t2].set_b0(f);
let t3 = (p + 1) as usize;
self.mem[t3].set_b1(c);
self.mem[(p + 1) as usize].set_rh(q);
self.mem[p as usize].set_b1(0);
result = p;
result }

pub fn new_lig_item(&mut self, mut c: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
let t1 = p as usize;
self.mem[t1].set_b1(c);
self.mem[(p + 1) as usize].set_rh(0);
result = p;
result }

pub fn new_disc(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(DISC_NODE);
self.mem[p as usize].set_b1(0);
self.mem[(p + 1) as usize].set_lh(0);
self.mem[(p + 1) as usize].set_rh(0);
result = p;
result }

pub fn new_math(&mut self, mut w: i32, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(MATH_NODE);
self.mem[p as usize].set_b1(s);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(w);
result = p;
result }

pub fn new_spec(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.get_node(GLUE_SPEC_SIZE);
let t1 = q as usize;
let t2 = self.mem[p as usize];
self.mem[t1] = t2;
self.mem[q as usize].set_rh(0);
let t4 = (q + WIDTH_OFFSET) as usize;
let t5 = self.mem[(p + WIDTH_OFFSET) as usize].int();
self.mem[t4].set_int(t5);
let t6 = (q + 2) as usize;
let t7 = self.mem[(p + 2) as usize].int();
self.mem[t6].set_int(t7);
let t8 = (q + 3) as usize;
let t9 = self.mem[(p + 3) as usize].int();
self.mem[t8].set_int(t9);
result = q;
result }

pub fn new_param_glue(&mut self, mut n: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(GLUE_NODE);
self.mem[p as usize].set_b1(n + 1);
self.mem[(p + 1) as usize].set_rh(0);
q = self.eqtb[(GLUE_BASE + n - ACTIVE_BASE) as usize].rh();
self.mem[(p + 1) as usize].set_lh(q);
let t5 = q as usize;
let t6 = self.mem[q as usize].rh() + 1;
self.mem[t5].set_rh(t6);
result = p;
result }

pub fn new_glue(&mut self, mut q: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(GLUE_NODE);
self.mem[p as usize].set_b1(NORMAL);
self.mem[(p + 1) as usize].set_rh(0);
self.mem[(p + 1) as usize].set_lh(q);
let t5 = q as usize;
let t6 = self.mem[q as usize].rh() + 1;
self.mem[t5].set_rh(t6);
result = p;
result }

pub fn new_skip_param(&mut self, mut n: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
self.temp_ptr = self.new_spec(self.eqtb[(GLUE_BASE + n - ACTIVE_BASE) as usize].rh());
p = self.new_glue(self.temp_ptr);
let t1 = self.temp_ptr as usize;
self.mem[t1].set_rh(0);
self.mem[p as usize].set_b1(n + 1);
result = p;
result }

pub fn new_kern(&mut self, mut w: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(KERN_NODE);
self.mem[p as usize].set_b1(NORMAL);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(w);
result = p;
result }

pub fn new_penalty(&mut self, mut m: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(SMALL_NODE_SIZE);
self.mem[p as usize].set_b0(PENALTY_NODE);
self.mem[p as usize].set_b1(0);
self.mem[(p + 1) as usize].set_int(m);
result = p;
result }

pub fn short_display(&mut self, mut p: i32) {
let mut n: i32 = Default::default();
while p > self.size.mem_min {
if p >= self.hi_mem_min {
if p <= self.mem_end {
if self.mem[p as usize].b0() != self.font_in_short_display {
if (self.mem[p as usize].b0() < FONT_BASE) || (self.mem[p as usize].b0() > self.size.font_max) {
self.print_char(42);
} else {
self.print_esc(self.hash[(FONT_ID_BASE + self.mem[p as usize].b0() - HASH_BASE) as usize].rh());
if self.ltx_on {
self.ltx_print_spread(self.mem[p as usize].b0());
}
}
self.print_char(32);
self.font_in_short_display = self.mem[p as usize].b0();
}
self.print(self.mem[p as usize].b1() - MIN_QUARTERWORD);
}
} else {
match self.mem[p as usize].b0() {
0 | 1 | 3 | 8 | 4 | 5 | 13 => { // hlist_node, vlist_node, ins_node, whatsit_node, mark_node, adjust_node, unset_node
self.print(309);
}
2 => { // rule_node
self.print_char(124);
}
10 => { // glue_node
if self.mem[(p + 1) as usize].lh() != self.size.mem_bot {
self.print_char(32);
}
}
9 => { // math_node
if self.mem[p as usize].b1() >= L_CODE {
self.print(309);
} else {
self.print_char(36);
}
}
6 => { // ligature_node
self.short_display(self.mem[(p + 1) as usize].rh());
}
7 => { // disc_node
self.short_display(self.mem[(p + 1) as usize].lh());
self.short_display(self.mem[(p + 1) as usize].rh());
n = self.mem[p as usize].b1();
while n > 0 {
if self.mem[p as usize].rh() != 0 {
p = self.mem[p as usize].rh();
}
n = n - 1;
}
}
_ => {
}
}
}
p = self.mem[p as usize].rh();
}
}

pub fn print_font_and_char(&mut self, mut p: i32) {
if p > self.mem_end {
self.print_esc(310);
} else {
if (self.mem[p as usize].b0() < FONT_BASE) || (self.mem[p as usize].b0() > self.size.font_max) {
self.print_char(42);
} else {
self.print_esc(self.hash[(FONT_ID_BASE + self.mem[p as usize].b0() - HASH_BASE) as usize].rh());
if self.ltx_on {
self.ltx_print_spread(self.mem[p as usize].b0());
}
}
self.print_char(32);
self.print(self.mem[p as usize].b1() - MIN_QUARTERWORD);
}
}

pub fn print_mark(&mut self, mut p: i32) {
self.print_char(123);
if (p < self.hi_mem_min) || (p > self.mem_end) {
self.print_esc(310);
} else {
self.show_token_list(self.mem[p as usize].rh(), 0, self.size.max_print_line - 10);
}
self.print_char(125);
}

pub fn print_rule_dimen(&mut self, mut d: i32) {
if d == (-1073741824) {
self.print_char(42);
} else {
self.print_scaled(d);
}
}

pub fn print_glue(&mut self, mut d: i32, mut order: i32, mut s: i32) {
self.print_scaled(d);
if (order < NORMAL) || (order > FILLL) {
self.print(311);
} else {
if order > NORMAL {
self.print(312);
while order > FIL {
self.print_char(108);
order = order - 1;
}
} else {
if s != 0 {
self.print(s);
}
}
}
}

pub fn print_spec(&mut self, mut p: i32, mut s: i32) {
if (p < self.size.mem_min) || (p >= self.lo_mem_max) {
self.print_char(42);
} else {
self.print_scaled(self.mem[(p + WIDTH_OFFSET) as usize].int());
if s != 0 {
self.print(s);
}
if self.mem[(p + 2) as usize].int() != 0 {
self.print(313);
self.print_glue(self.mem[(p + 2) as usize].int(), self.mem[p as usize].b0(), s);
}
if self.mem[(p + 3) as usize].int() != 0 {
self.print(314);
self.print_glue(self.mem[(p + 3) as usize].int(), self.mem[p as usize].b1(), s);
}
}
}

pub fn print_fam_and_char(&mut self, mut p: i32) {
self.print_esc(469);
self.print_int(self.mem[p as usize].b0());
self.print_char(32);
self.print(self.mem[p as usize].b1() - MIN_QUARTERWORD);
}

pub fn print_delimiter(&mut self, mut p: i32) {
let mut a: i32 = Default::default();
a = ((self.mem[p as usize].b0() * 256) + self.mem[p as usize].b1()) - MIN_QUARTERWORD;
a = (((a * 4096) + (self.mem[p as usize].b2() * 256)) + self.mem[p as usize].b3()) - MIN_QUARTERWORD;
if a < 0 {
self.print_int(a);
} else {
self.print_hex(a);
}
}

pub fn show_info(&mut self) {
self.show_node_list(self.mem[self.temp_ptr as usize].lh());
}

pub fn print_subsidiary_data(&mut self, mut p: i32, mut c: i32) {
if (self.pool_ptr - self.str_start[self.str_ptr as usize]) >= self.depth_threshold {
if self.mem[p as usize].rh() != EMPTY {
self.print(315);
}
} else {
let t1 = self.pool_ptr as usize;
let t2 = (c) as u8;
self.str_pool[t1] = t2;
self.pool_ptr = self.pool_ptr + 1;
self.temp_ptr = p;
match self.mem[p as usize].rh() {
1 => { // math_char
self.print_ln();
self.print_current_string();
self.print_fam_and_char(p);
}
2 => { // sub_box
self.show_info();
}
3 => { // sub_mlist
if self.mem[p as usize].lh() == 0 {
self.print_ln();
self.print_current_string();
self.print(871);
} else {
self.show_info();
}
}
_ => {
}
}
self.pool_ptr = self.pool_ptr - 1;
}
}

pub fn print_style(&mut self, mut c: i32) {
match c / 2 {
0 => { // 0
self.print_esc(872);
}
1 => { // 1
self.print_esc(873);
}
2 => { // 2
self.print_esc(874);
}
3 => { // 3
self.print_esc(875);
}
_ => {
self.print(876);
}
}
}

pub fn print_skip_param(&mut self, mut n: i32) {
match n {
0 => { // line_skip_code
self.print_esc(381);
}
1 => { // baseline_skip_code
self.print_esc(382);
}
2 => { // par_skip_code
self.print_esc(383);
}
3 => { // above_display_skip_code
self.print_esc(384);
}
4 => { // below_display_skip_code
self.print_esc(385);
}
5 => { // above_display_short_skip_code
self.print_esc(386);
}
6 => { // below_display_short_skip_code
self.print_esc(387);
}
7 => { // left_skip_code
self.print_esc(388);
}
8 => { // right_skip_code
self.print_esc(389);
}
9 => { // top_skip_code
self.print_esc(390);
}
10 => { // split_top_skip_code
self.print_esc(391);
}
11 => { // tab_skip_code
self.print_esc(392);
}
12 => { // space_skip_code
self.print_esc(393);
}
13 => { // xspace_skip_code
self.print_esc(394);
}
14 => { // par_fill_skip_code
self.print_esc(395);
}
15 => { // thin_mu_skip_code
self.print_esc(396);
}
16 => { // med_mu_skip_code
self.print_esc(397);
}
17 => { // thick_mu_skip_code
self.print_esc(398);
}
_ => {
self.print(399);
}
}
}

pub fn show_node_list(&mut self, mut p: i32) {
let mut n: i32 = Default::default();
let mut g: f64 = Default::default();
'exit_on1: {
if (self.pool_ptr - self.str_start[self.str_ptr as usize]) > self.depth_threshold {
if p > 0 {
self.print(315);
}
break 'exit_on1;
}
n = 0;
while p > self.size.mem_min {
self.print_ln();
self.print_current_string();
if p > self.mem_end {
self.print(316);
break 'exit_on1;
}
n = n + 1;
if n > self.breadth_max {
self.print(317);
break 'exit_on1;
}
if p >= self.hi_mem_min {
self.print_font_and_char(p);
} else {
match self.mem[p as usize].b0() {
0 | 1 | 13 => { // hlist_node, vlist_node, unset_node
if self.mem[p as usize].b0() == HLIST_NODE {
self.print_esc(104);
} else {
if self.mem[p as usize].b0() == VLIST_NODE {
self.print_esc(118);
} else {
self.print_esc(319);
}
}
self.print(320);
self.print_scaled(self.mem[(p + HEIGHT_OFFSET) as usize].int());
self.print_char(43);
self.print_scaled(self.mem[(p + DEPTH_OFFSET) as usize].int());
self.print(321);
self.print_scaled(self.mem[(p + WIDTH_OFFSET) as usize].int());
if self.mem[p as usize].b0() == UNSET_NODE {
if self.mem[p as usize].b1() != MIN_QUARTERWORD {
self.print(287);
self.print_int((self.mem[p as usize].b1() - MIN_QUARTERWORD) + 1);
self.print(323);
}
if self.mem[(p + GLUE_OFFSET) as usize].int() != 0 {
self.print(324);
self.print_glue(self.mem[(p + GLUE_OFFSET) as usize].int(), self.mem[(p + LIST_OFFSET) as usize].b1(), 0);
}
if self.mem[(p + 4) as usize].int() != 0 {
self.print(325);
self.print_glue(self.mem[(p + 4) as usize].int(), self.mem[(p + LIST_OFFSET) as usize].b0(), 0);
}
} else {
g = self.mem[(p + GLUE_OFFSET) as usize].gr();
if (g != 0.0) && (self.mem[(p + LIST_OFFSET) as usize].b0() != NORMAL) {
self.print(326);
if self.mem[(p + LIST_OFFSET) as usize].b0() == SHRINKING {
self.print(327);
}
if self.mem[(p + GLUE_OFFSET) as usize].int().abs() < 1048576 {
self.print(328);
} else {
if g.abs() > 20000.0 {
if g > 0.0 {
self.print_char(62);
} else {
self.print(329);
}
self.print_glue(20000 * 65536, self.mem[(p + LIST_OFFSET) as usize].b1(), 0);
} else {
self.print_glue(round(f64::from(65536) * g), self.mem[(p + LIST_OFFSET) as usize].b1(), 0);
}
}
}
if self.mem[(p + 4) as usize].int() != 0 {
self.print(322);
self.print_scaled(self.mem[(p + 4) as usize].int());
}
if self.etex_mode == 1 {
if (self.mem[p as usize].b0() == HLIST_NODE) && ((self.mem[p as usize].b1() - MIN_QUARTERWORD) == DLIST) {
self.print(1365);
}
}
}
let t2 = self.pool_ptr as usize;
let t3 = (46) as u8;
self.str_pool[t2] = t3;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + LIST_OFFSET) as usize].rh());
self.pool_ptr = self.pool_ptr - 1;
}
2 => { // rule_node
self.print_esc(330);
self.print_rule_dimen(self.mem[(p + HEIGHT_OFFSET) as usize].int());
self.print_char(43);
self.print_rule_dimen(self.mem[(p + DEPTH_OFFSET) as usize].int());
self.print(321);
self.print_rule_dimen(self.mem[(p + WIDTH_OFFSET) as usize].int());
}
3 => { // ins_node
self.print_esc(331);
self.print_int(self.mem[p as usize].b1() - MIN_QUARTERWORD);
self.print(332);
self.print_scaled(self.mem[(p + HEIGHT_OFFSET) as usize].int());
self.print(333);
self.print_spec(self.mem[(p + 4) as usize].rh(), 0);
self.print_char(44);
self.print_scaled(self.mem[(p + DEPTH_OFFSET) as usize].int());
self.print(334);
self.print_int(self.mem[(p + 1) as usize].int());
let t4 = self.pool_ptr as usize;
let t5 = (46) as u8;
self.str_pool[t4] = t5;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 4) as usize].lh());
self.pool_ptr = self.pool_ptr - 1;
}
8 => { // whatsit_node
match self.mem[p as usize].b1() {
0 => { // open_node
self.print_write_whatsit(1299, p);
self.print_char(61);
self.print_file_name(self.mem[(p + 1) as usize].rh(), self.mem[(p + 2) as usize].lh(), self.mem[(p + 2) as usize].rh());
}
1 => { // write_node
self.print_write_whatsit(603, p);
self.print_mark(self.mem[(p + 1) as usize].rh());
}
2 => { // close_node
self.print_write_whatsit(1300, p);
}
3 => { // special_node
self.print_esc(1301);
self.print_mark(self.mem[(p + 1) as usize].rh());
}
4 => { // language_node
self.print_esc(1303);
self.print_int(self.mem[(p + 1) as usize].rh());
self.print(1304);
self.print_int(self.mem[(p + 1) as usize].b0());
self.print_char(44);
self.print_int(self.mem[(p + 1) as usize].b1());
self.print_char(41);
}
_ => {
self.ltx_show_node(p);
}
}
}
10 => { // glue_node
if self.mem[p as usize].b1() >= A_LEADERS {
self.print_esc(339);
if self.mem[p as usize].b1() == C_LEADERS {
self.print_char(99);
} else {
if self.mem[p as usize].b1() == X_LEADERS {
self.print_char(120);
}
}
self.print(340);
self.print_spec(self.mem[(p + 1) as usize].lh(), 0);
let t6 = self.pool_ptr as usize;
let t7 = (46) as u8;
self.str_pool[t6] = t7;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 1) as usize].rh());
self.pool_ptr = self.pool_ptr - 1;
} else {
self.print_esc(335);
if self.mem[p as usize].b1() != NORMAL {
self.print_char(40);
if self.mem[p as usize].b1() < COND_MATH_GLUE {
self.print_skip_param(self.mem[p as usize].b1() - 1);
} else {
if self.mem[p as usize].b1() == COND_MATH_GLUE {
self.print_esc(336);
} else {
self.print_esc(337);
}
}
self.print_char(41);
}
if self.mem[p as usize].b1() != COND_MATH_GLUE {
self.print_char(32);
if self.mem[p as usize].b1() < COND_MATH_GLUE {
self.print_spec(self.mem[(p + 1) as usize].lh(), 0);
} else {
self.print_spec(self.mem[(p + 1) as usize].lh(), 338);
}
}
}
}
11 => { // kern_node
if self.mem[p as usize].b1() != MU_GLUE {
self.print_esc(341);
if (self.mem[p as usize].b1() != NORMAL) && (!(((!(p >= self.hi_mem_min)) && (self.mem[p as usize].b0() == KERN_NODE)) && ((self.mem[p as usize].b1() == LEFT_MARGIN) || (self.mem[p as usize].b1() == RIGHT_MARGIN)))) {
self.print_char(32);
}
self.print_scaled(self.mem[(p + WIDTH_OFFSET) as usize].int());
if self.mem[p as usize].b1() == ACC_KERN {
self.print(342);
}
if self.mem[p as usize].b1() == LEFT_MARGIN {
self.print(343);
}
if self.mem[p as usize].b1() == RIGHT_MARGIN {
self.print(344);
}
} else {
self.print_esc(345);
self.print_scaled(self.mem[(p + WIDTH_OFFSET) as usize].int());
self.print(338);
}
}
9 => { // math_node
if self.mem[p as usize].b1() > AFTER {
if (self.mem[p as usize].b1() & 1 != 0) {
self.print_esc(346);
} else {
self.print_esc(347);
}
if self.mem[p as usize].b1() > R_CODE {
self.print_char(82);
} else {
if self.mem[p as usize].b1() > L_CODE {
self.print_char(76);
} else {
self.print_char(77);
}
}
} else {
self.print_esc(348);
if self.mem[p as usize].b1() == BEFORE {
self.print(349);
} else {
self.print(350);
}
if self.mem[(p + WIDTH_OFFSET) as usize].int() != 0 {
self.print(351);
self.print_scaled(self.mem[(p + WIDTH_OFFSET) as usize].int());
}
}
}
6 => { // ligature_node
self.print_font_and_char(p + 1);
self.print(352);
if self.mem[p as usize].b1() > 1 {
self.print_char(124);
}
self.font_in_short_display = self.mem[(p + 1) as usize].b0();
self.short_display(self.mem[(p + 1) as usize].rh());
if (self.mem[p as usize].b1() & 1 != 0) {
self.print_char(124);
}
self.print_char(41);
}
12 => { // penalty_node
self.print_esc(353);
self.print_int(self.mem[(p + 1) as usize].int());
}
7 => { // disc_node
self.print_esc(354);
if self.mem[p as usize].b1() > 0 {
self.print(355);
self.print_int(self.mem[p as usize].b1());
}
let t8 = self.pool_ptr as usize;
let t9 = (46) as u8;
self.str_pool[t8] = t9;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 1) as usize].lh());
self.pool_ptr = self.pool_ptr - 1;
let t10 = self.pool_ptr as usize;
let t11 = (124) as u8;
self.str_pool[t10] = t11;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 1) as usize].rh());
self.pool_ptr = self.pool_ptr - 1;
}
4 => { // mark_node
self.print_esc(356);
if self.mem[(p + 1) as usize].lh() != 0 {
self.print_char(115);
self.print_int(self.mem[(p + 1) as usize].lh());
}
self.print_mark(self.mem[(p + 1) as usize].rh());
}
5 => { // adjust_node
self.print_esc(357);
let t12 = self.pool_ptr as usize;
let t13 = (46) as u8;
self.str_pool[t12] = t13;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 1) as usize].int());
self.pool_ptr = self.pool_ptr - 1;
}
14 => { // style_node
self.print_style(self.mem[p as usize].b1());
}
15 => { // choice_node
self.print_esc(528);
let t14 = self.pool_ptr as usize;
let t15 = (68) as u8;
self.str_pool[t14] = t15;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 1) as usize].lh());
self.pool_ptr = self.pool_ptr - 1;
let t16 = self.pool_ptr as usize;
let t17 = (84) as u8;
self.str_pool[t16] = t17;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 1) as usize].rh());
self.pool_ptr = self.pool_ptr - 1;
let t18 = self.pool_ptr as usize;
let t19 = (83) as u8;
self.str_pool[t18] = t19;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 2) as usize].lh());
self.pool_ptr = self.pool_ptr - 1;
let t20 = self.pool_ptr as usize;
let t21 = (115) as u8;
self.str_pool[t20] = t21;
self.pool_ptr = self.pool_ptr + 1;
self.show_node_list(self.mem[(p + 2) as usize].rh());
self.pool_ptr = self.pool_ptr - 1;
}
16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 27 | 26 | 29 | 28 | 30 | 31 => { // ord_noad, op_noad, bin_noad, rel_noad, open_noad, close_noad, punct_noad, inner_noad, radical_noad, over_noad, under_noad, vcenter_noad, accent_noad, left_noad, right_noad
match self.mem[p as usize].b0() {
16 => { // ord_noad
self.print_esc(877);
}
17 => { // op_noad
self.print_esc(878);
}
18 => { // bin_noad
self.print_esc(879);
}
19 => { // rel_noad
self.print_esc(880);
}
20 => { // open_noad
self.print_esc(881);
}
21 => { // close_noad
self.print_esc(882);
}
22 => { // punct_noad
self.print_esc(883);
}
23 => { // inner_noad
self.print_esc(884);
}
27 => { // over_noad
self.print_esc(885);
}
26 => { // under_noad
self.print_esc(886);
}
29 => { // vcenter_noad
self.print_esc(543);
}
24 => { // radical_noad
self.print_esc(537);
self.print_delimiter(p + 4);
}
28 => { // accent_noad
self.print_esc(511);
self.print_fam_and_char(p + 4);
}
30 => { // left_noad
self.print_esc(887);
self.print_delimiter(p + 1);
}
31 => { // right_noad
if self.mem[p as usize].b1() == NORMAL {
self.print_esc(888);
} else {
self.print_esc(889);
}
self.print_delimiter(p + 1);
}
_ => {
}
}
if self.mem[p as usize].b0() < LEFT_NOAD {
if self.mem[p as usize].b1() != NORMAL {
if self.mem[p as usize].b1() == LIMITS {
self.print_esc(890);
} else {
self.print_esc(891);
}
}
self.print_subsidiary_data(p + 1, 46);
}
self.print_subsidiary_data(p + 2, 94);
self.print_subsidiary_data(p + 3, 95);
}
25 => { // fraction_noad
self.print_esc(892);
if self.mem[(p + WIDTH_OFFSET) as usize].int() == 1073741824 {
self.print(893);
} else {
self.print_scaled(self.mem[(p + WIDTH_OFFSET) as usize].int());
}
if (((self.mem[(p + 4) as usize].b0() != 0) || (self.mem[(p + 4) as usize].b1() != MIN_QUARTERWORD)) || (self.mem[(p + 4) as usize].b2() != 0)) || (self.mem[(p + 4) as usize].b3() != MIN_QUARTERWORD) {
self.print(894);
self.print_delimiter(p + 4);
}
if (((self.mem[(p + 5) as usize].b0() != 0) || (self.mem[(p + 5) as usize].b1() != MIN_QUARTERWORD)) || (self.mem[(p + 5) as usize].b2() != 0)) || (self.mem[(p + 5) as usize].b3() != MIN_QUARTERWORD) {
self.print(895);
self.print_delimiter(p + 5);
}
self.print_subsidiary_data(p + 2, 92);
self.print_subsidiary_data(p + 3, 47);
}
_ => {
self.print(318);
}
}
}
p = self.mem[p as usize].rh();
}
}
}

pub fn show_box(&mut self, mut p: i32) {
self.depth_threshold = self.eqtb[(INT_BASE + SHOW_BOX_DEPTH_CODE - ACTIVE_BASE) as usize].int();
self.breadth_max = self.eqtb[(INT_BASE + SHOW_BOX_BREADTH_CODE - ACTIVE_BASE) as usize].int();
if self.breadth_max <= 0 {
self.breadth_max = 5;
}
if (self.pool_ptr + self.depth_threshold) >= self.size.pool_size {
self.depth_threshold = (self.size.pool_size - self.pool_ptr) - 1;
}
self.show_node_list(p);
self.print_ln();
}

pub fn delete_token_ref(&mut self, mut p: i32) {
if self.mem[p as usize].lh() == 0 {
self.flush_list(p);
} else {
let t1 = p as usize;
let t2 = self.mem[p as usize].lh() - 1;
self.mem[t1].set_lh(t2);
}
}

pub fn delete_glue_ref(&mut self, mut p: i32) {
if self.mem[p as usize].rh() == 0 {
self.free_node(p, GLUE_SPEC_SIZE);
} else {
let t1 = p as usize;
let t2 = self.mem[p as usize].rh() - 1;
self.mem[t1].set_rh(t2);
}
}

pub fn flush_node_list(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
while p != 0 {
q = self.mem[p as usize].rh();
if p >= self.hi_mem_min {
let t1 = p as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = p;
self.dyn_used = self.dyn_used - 1;
} else {
'done_on3: {
match self.mem[p as usize].b0() {
0 | 1 | 13 => { // hlist_node, vlist_node, unset_node
self.flush_node_list(self.mem[(p + LIST_OFFSET) as usize].rh());
self.free_node(p, BOX_NODE_SIZE);
break 'done_on3;
}
2 => { // rule_node
self.free_node(p, RULE_NODE_SIZE);
break 'done_on3;
}
3 => { // ins_node
self.flush_node_list(self.mem[(p + 4) as usize].lh());
self.delete_glue_ref(self.mem[(p + 4) as usize].rh());
self.free_node(p, INS_NODE_SIZE);
break 'done_on3;
}
8 => { // whatsit_node
match self.mem[p as usize].b1() {
0 => { // open_node
self.free_node(p, OPEN_NODE_SIZE);
}
1 | 3 => { // write_node, special_node
self.delete_token_ref(self.mem[(p + 1) as usize].rh());
self.free_node(p, WRITE_NODE_SIZE);
break 'done_on3;
}
2 | 4 => { // close_node, language_node
self.free_node(p, SMALL_NODE_SIZE);
}
_ => {
self.free_node(p, LTX_NODE_SIZE);
}
}
break 'done_on3;
}
10 => { // glue_node
if self.mem[self.mem[(p + 1) as usize].lh() as usize].rh() == 0 {
self.free_node(self.mem[(p + 1) as usize].lh(), GLUE_SPEC_SIZE);
} else {
let t4 = self.mem[(p + 1) as usize].lh() as usize;
let t5 = self.mem[self.mem[(p + 1) as usize].lh() as usize].rh() - 1;
self.mem[t4].set_rh(t5);
}
if self.mem[(p + 1) as usize].rh() != 0 {
self.flush_node_list(self.mem[(p + 1) as usize].rh());
}
}
11 | 9 | 12 => { // kern_node, math_node, penalty_node
}
6 => { // ligature_node
self.flush_node_list(self.mem[(p + 1) as usize].rh());
}
4 => { // mark_node
self.delete_token_ref(self.mem[(p + 1) as usize].rh());
}
7 => { // disc_node
self.flush_node_list(self.mem[(p + 1) as usize].lh());
self.flush_node_list(self.mem[(p + 1) as usize].rh());
}
5 => { // adjust_node
self.flush_node_list(self.mem[(p + 1) as usize].int());
}
14 => { // style_node
self.free_node(p, STYLE_NODE_SIZE);
break 'done_on3;
}
15 => { // choice_node
self.flush_node_list(self.mem[(p + 1) as usize].lh());
self.flush_node_list(self.mem[(p + 1) as usize].rh());
self.flush_node_list(self.mem[(p + 2) as usize].lh());
self.flush_node_list(self.mem[(p + 2) as usize].rh());
self.free_node(p, STYLE_NODE_SIZE);
break 'done_on3;
}
16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 27 | 26 | 29 | 28 => { // ord_noad, op_noad, bin_noad, rel_noad, open_noad, close_noad, punct_noad, inner_noad, radical_noad, over_noad, under_noad, vcenter_noad, accent_noad
if self.mem[(p + 1) as usize].rh() >= SUB_BOX {
self.flush_node_list(self.mem[(p + 1) as usize].lh());
}
if self.mem[(p + 2) as usize].rh() >= SUB_BOX {
self.flush_node_list(self.mem[(p + 2) as usize].lh());
}
if self.mem[(p + 3) as usize].rh() >= SUB_BOX {
self.flush_node_list(self.mem[(p + 3) as usize].lh());
}
if self.mem[p as usize].b0() == RADICAL_NOAD {
self.free_node(p, RADICAL_NOAD_SIZE);
} else {
if self.mem[p as usize].b0() == ACCENT_NOAD {
self.free_node(p, ACCENT_NOAD_SIZE);
} else {
self.free_node(p, NOAD_SIZE);
}
}
break 'done_on3;
}
30 | 31 => { // left_noad, right_noad
self.free_node(p, NOAD_SIZE);
break 'done_on3;
}
25 => { // fraction_noad
self.flush_node_list(self.mem[(p + 2) as usize].lh());
self.flush_node_list(self.mem[(p + 3) as usize].lh());
self.free_node(p, FRACTION_NOAD_SIZE);
break 'done_on3;
}
_ => {
self.confusion(358);
}
}
self.free_node(p, SMALL_NODE_SIZE);
}
}
p = q;
}
}

pub fn copy_node_list(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut h: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut words: i32 = Default::default();
h = self.get_avail();
q = h;
while p != 0 {
words = 1;
if p >= self.hi_mem_min {
r = self.get_avail();
} else {
match self.mem[p as usize].b0() {
0 | 1 | 13 => { // hlist_node, vlist_node, unset_node
r = self.get_node(BOX_NODE_SIZE);
let t1 = (r + 6) as usize;
let t2 = self.mem[(p + 6) as usize];
self.mem[t1] = t2;
let t3 = (r + 5) as usize;
let t4 = self.mem[(p + 5) as usize];
self.mem[t3] = t4;
let t5 = self.copy_node_list(self.mem[(p + LIST_OFFSET) as usize].rh());
let t6 = (r + LIST_OFFSET) as usize;
self.mem[t6].set_rh(t5);
words = 5;
}
2 => { // rule_node
r = self.get_node(RULE_NODE_SIZE);
words = RULE_NODE_SIZE;
}
3 => { // ins_node
r = self.get_node(INS_NODE_SIZE);
let t7 = (r + 4) as usize;
let t8 = self.mem[(p + 4) as usize];
self.mem[t7] = t8;
let t9 = self.mem[(p + 4) as usize].rh() as usize;
let t10 = self.mem[self.mem[(p + 4) as usize].rh() as usize].rh() + 1;
self.mem[t9].set_rh(t10);
let t11 = self.copy_node_list(self.mem[(p + 4) as usize].lh());
let t12 = (r + 4) as usize;
self.mem[t12].set_lh(t11);
words = INS_NODE_SIZE - 1;
}
8 => { // whatsit_node
match self.mem[p as usize].b1() {
0 => { // open_node
r = self.get_node(OPEN_NODE_SIZE);
words = OPEN_NODE_SIZE;
}
1 | 3 => { // write_node, special_node
r = self.get_node(WRITE_NODE_SIZE);
let t13 = self.mem[(p + 1) as usize].rh() as usize;
let t14 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t13].set_lh(t14);
words = WRITE_NODE_SIZE;
}
2 | 4 => { // close_node, language_node
r = self.get_node(SMALL_NODE_SIZE);
words = SMALL_NODE_SIZE;
}
_ => {
r = self.get_node(LTX_NODE_SIZE);
words = LTX_NODE_SIZE;
}
}
}
10 => { // glue_node
r = self.get_node(SMALL_NODE_SIZE);
let t15 = self.mem[(p + 1) as usize].lh() as usize;
let t16 = self.mem[self.mem[(p + 1) as usize].lh() as usize].rh() + 1;
self.mem[t15].set_rh(t16);
let t17 = (r + 1) as usize;
let t18 = self.mem[(p + 1) as usize].lh();
self.mem[t17].set_lh(t18);
let t19 = self.copy_node_list(self.mem[(p + 1) as usize].rh());
let t20 = (r + 1) as usize;
self.mem[t20].set_rh(t19);
}
11 | 9 | 12 => { // kern_node, math_node, penalty_node
r = self.get_node(SMALL_NODE_SIZE);
words = SMALL_NODE_SIZE;
}
6 => { // ligature_node
r = self.get_node(SMALL_NODE_SIZE);
let t21 = (r + 1) as usize;
let t22 = self.mem[(p + 1) as usize];
self.mem[t21] = t22;
let t23 = self.copy_node_list(self.mem[(p + 1) as usize].rh());
let t24 = (r + 1) as usize;
self.mem[t24].set_rh(t23);
}
7 => { // disc_node
r = self.get_node(SMALL_NODE_SIZE);
let t25 = self.copy_node_list(self.mem[(p + 1) as usize].lh());
let t26 = (r + 1) as usize;
self.mem[t26].set_lh(t25);
let t27 = self.copy_node_list(self.mem[(p + 1) as usize].rh());
let t28 = (r + 1) as usize;
self.mem[t28].set_rh(t27);
}
4 => { // mark_node
r = self.get_node(SMALL_NODE_SIZE);
let t29 = self.mem[(p + 1) as usize].rh() as usize;
let t30 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t29].set_lh(t30);
words = SMALL_NODE_SIZE;
}
5 => { // adjust_node
r = self.get_node(SMALL_NODE_SIZE);
let t31 = self.copy_node_list(self.mem[(p + 1) as usize].int());
let t32 = (r + 1) as usize;
self.mem[t32].set_int(t31);
}
_ => {
self.confusion(359);
}
}
}
while words > 0 {
words = words - 1;
let t33 = (r + words) as usize;
let t34 = self.mem[(p + words) as usize];
self.mem[t33] = t34;
}
self.mem[q as usize].set_rh(r);
q = r;
p = self.mem[p as usize].rh();
}
self.mem[q as usize].set_rh(0);
q = self.mem[h as usize].rh();
let t37 = h as usize;
let t38 = self.avail;
self.mem[t37].set_rh(t38);
self.avail = h;
self.dyn_used = self.dyn_used - 1;
result = q;
result }

pub fn print_mode(&mut self, mut m: i32) {
if m > 0 {
match m / (MAX_COMMAND + 1) {
0 => { // 0
self.print(360);
}
1 => { // 1
self.print(361);
}
2 => { // 2
self.print(362);
}
_ => {
}
}
} else {
if m == 0 {
self.print(363);
} else {
match (-m) / (MAX_COMMAND + 1) {
0 => { // 0
self.print(364);
}
1 => { // 1
self.print(365);
}
2 => { // 2
self.print(348);
}
_ => {
}
}
}
}
self.print(366);
}

pub fn push_nest(&mut self) {
if self.nest_ptr > self.max_nest_stack {
self.max_nest_stack = self.nest_ptr;
if self.nest_ptr == self.size.nest_size {
self.overflow(367, self.size.nest_size);
}
}
let t1 = self.nest_ptr as usize;
let t2 = self.cur_list;
self.nest[t1] = t2;
self.nest_ptr = self.nest_ptr + 1;
let t3 = self.get_avail();
self.cur_list.head_field = t3;
self.cur_list.tail_field = self.cur_list.head_field;
self.cur_list.pg_field = 0;
self.cur_list.ml_field = self.line;
self.cur_list.etex_aux_field = 0;
}

pub fn pop_nest(&mut self) {
let t1 = self.cur_list.head_field as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = self.cur_list.head_field;
self.dyn_used = self.dyn_used - 1;
self.nest_ptr = self.nest_ptr - 1;
self.cur_list = self.nest[self.nest_ptr as usize];
}

pub fn print_totals(&mut self) {
self.print_scaled(self.page_so_far[1]);
if self.page_so_far[2] != 0 {
self.print(313);
self.print_scaled(self.page_so_far[2]);
self.print(339);
}
if self.page_so_far[3] != 0 {
self.print(313);
self.print_scaled(self.page_so_far[3]);
self.print(312);
}
if self.page_so_far[4] != 0 {
self.print(313);
self.print_scaled(self.page_so_far[4]);
self.print(990);
}
if self.page_so_far[5] != 0 {
self.print(313);
self.print_scaled(self.page_so_far[5]);
self.print(991);
}
if self.page_so_far[6] != 0 {
self.print(314);
self.print_scaled(self.page_so_far[6]);
}
}

pub fn show_activities(&mut self) {
let mut p: i32 = Default::default();
let mut m: i32 = Default::default();
let mut a: Word = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
let t1 = self.nest_ptr as usize;
let t2 = self.cur_list;
self.nest[t1] = t2;
self.print_nl(339);
self.print_ln();
for t3 in (0..=self.nest_ptr).rev() { p = t3;
m = self.nest[p as usize].mode_field;
a = self.nest[p as usize].aux_field;
self.print_nl(368);
self.print_mode(m);
self.print(369);
self.print_int(self.nest[p as usize].ml_field.abs());
if m == HMODE {
if self.nest[p as usize].pg_field != 8585216 {
self.print(370);
self.print_int(self.nest[p as usize].pg_field % 65536);
self.print(371);
self.print_int(self.nest[p as usize].pg_field / 4194304);
self.print_char(44);
self.print_int((self.nest[p as usize].pg_field / 65536) % 64);
self.print_char(41);
}
}
if self.nest[p as usize].ml_field < 0 {
self.print(372);
}
if p == 0 {
if (self.size.mem_top - 2) != self.page_tail {
self.print_nl(992);
if self.output_active {
self.print(993);
}
self.show_box(self.mem[(self.size.mem_top - 2) as usize].rh());
if self.page_contents > EMPTY {
self.print_nl(994);
self.print_totals();
self.print_nl(995);
self.print_scaled(self.page_so_far[0]);
r = self.mem[self.size.mem_top as usize].rh();
while r != self.size.mem_top {
self.print_ln();
self.print_esc(331);
t = self.mem[r as usize].b1() - MIN_QUARTERWORD;
self.print_int(t);
self.print(996);
if self.eqtb[(COUNT_BASE + t - ACTIVE_BASE) as usize].int() == 1000 {
t = self.mem[(r + HEIGHT_OFFSET) as usize].int();
} else {
t = self.x_over_n(self.mem[(r + HEIGHT_OFFSET) as usize].int(), 1000) * self.eqtb[(COUNT_BASE + t - ACTIVE_BASE) as usize].int();
}
self.print_scaled(t);
if self.mem[r as usize].b0() == SPLIT_UP {
q = self.size.mem_top - 2;
t = 0;
loop {
q = self.mem[q as usize].rh();
if (self.mem[q as usize].b0() == INS_NODE) && (self.mem[q as usize].b1() == self.mem[r as usize].b1()) {
t = t + 1;
}
if q == self.mem[(r + 1) as usize].lh() { break; } }
self.print(997);
self.print_int(t);
self.print(998);
}
r = self.mem[r as usize].rh();
}
}
}
if self.mem[(self.size.mem_top - 1) as usize].rh() != 0 {
self.print_nl(373);
}
}
self.show_box(self.mem[self.nest[p as usize].head_field as usize].rh());
match m.abs() / (MAX_COMMAND + 1) {
0 => { // 0
self.print_nl(374);
if a.int() <= (-65536000) {
self.print(375);
} else {
self.print_scaled(a.int());
}
if self.nest[p as usize].pg_field != 0 {
self.print(376);
self.print_int(self.nest[p as usize].pg_field);
self.print(377);
if self.nest[p as usize].pg_field != 1 {
self.print_char(115);
}
}
}
1 => { // 1
self.print_nl(378);
self.print_int(a.lh());
if m > 0 {
if a.rh() > 0 {
self.print(379);
self.print_int(a.rh());
}
}
}
2 => { // 2
if a.int() != 0 {
self.print(380);
self.show_box(a.int());
}
}
_ => {
}
}
}
}

pub fn print_param(&mut self, mut n: i32) {
match n {
0 => { // pretolerance_code
self.print_esc(425);
}
1 => { // tolerance_code
self.print_esc(426);
}
2 => { // line_penalty_code
self.print_esc(427);
}
3 => { // hyphen_penalty_code
self.print_esc(428);
}
4 => { // ex_hyphen_penalty_code
self.print_esc(429);
}
5 => { // club_penalty_code
self.print_esc(430);
}
6 => { // widow_penalty_code
self.print_esc(431);
}
7 => { // display_widow_penalty_code
self.print_esc(432);
}
8 => { // broken_penalty_code
self.print_esc(433);
}
9 => { // bin_op_penalty_code
self.print_esc(434);
}
10 => { // rel_penalty_code
self.print_esc(435);
}
11 => { // pre_display_penalty_code
self.print_esc(436);
}
12 => { // post_display_penalty_code
self.print_esc(437);
}
13 => { // inter_line_penalty_code
self.print_esc(438);
}
14 => { // double_hyphen_demerits_code
self.print_esc(439);
}
15 => { // final_hyphen_demerits_code
self.print_esc(440);
}
16 => { // adj_demerits_code
self.print_esc(441);
}
17 => { // mag_code
self.print_esc(442);
}
18 => { // delimiter_factor_code
self.print_esc(443);
}
19 => { // looseness_code
self.print_esc(444);
}
20 => { // time_code
self.print_esc(445);
}
21 => { // day_code
self.print_esc(446);
}
22 => { // month_code
self.print_esc(447);
}
23 => { // year_code
self.print_esc(448);
}
24 => { // show_box_breadth_code
self.print_esc(449);
}
25 => { // show_box_depth_code
self.print_esc(450);
}
26 => { // hbadness_code
self.print_esc(451);
}
27 => { // vbadness_code
self.print_esc(452);
}
28 => { // pausing_code
self.print_esc(453);
}
29 => { // tracing_online_code
self.print_esc(454);
}
30 => { // tracing_macros_code
self.print_esc(455);
}
31 => { // tracing_stats_code
self.print_esc(456);
}
32 => { // tracing_paragraphs_code
self.print_esc(457);
}
33 => { // tracing_pages_code
self.print_esc(458);
}
34 => { // tracing_output_code
self.print_esc(459);
}
35 => { // tracing_lost_chars_code
self.print_esc(460);
}
36 => { // tracing_commands_code
self.print_esc(461);
}
37 => { // tracing_restores_code
self.print_esc(462);
}
38 => { // uc_hyph_code
self.print_esc(463);
}
39 => { // output_penalty_code
self.print_esc(464);
}
40 => { // max_dead_cycles_code
self.print_esc(465);
}
41 => { // hang_after_code
self.print_esc(466);
}
42 => { // floating_penalty_code
self.print_esc(467);
}
43 => { // global_defs_code
self.print_esc(468);
}
44 => { // cur_fam_code
self.print_esc(469);
}
45 => { // escape_char_code
self.print_esc(470);
}
46 => { // default_hyphen_char_code
self.print_esc(471);
}
47 => { // default_skew_char_code
self.print_esc(472);
}
48 => { // end_line_char_code
self.print_esc(473);
}
49 => { // new_line_char_code
self.print_esc(474);
}
50 => { // language_code
self.print_esc(475);
}
51 => { // left_hyphen_min_code
self.print_esc(476);
}
52 => { // right_hyphen_min_code
self.print_esc(477);
}
53 => { // holding_inserts_code
self.print_esc(478);
}
54 => { // error_context_lines_code
self.print_esc(479);
}
55 => { // tracing_assigns_code
self.print_esc(1313);
}
56 => { // tracing_groups_code
self.print_esc(1314);
}
57 => { // tracing_ifs_code
self.print_esc(1315);
}
58 => { // tracing_scan_tokens_code
self.print_esc(1316);
}
59 => { // tracing_nesting_code
self.print_esc(1317);
}
60 => { // pre_display_direction_code
self.print_esc(1318);
}
61 => { // last_line_fit_code
self.print_esc(1319);
}
62 => { // saving_vdiscards_code
self.print_esc(1320);
}
63 => { // saving_hyph_codes_code
self.print_esc(1321);
}
64 => { // etex_state_code+texxet_code
self.print_esc(1360);
}
_ => {
self.ltx_print(ASSIGN_INT, INT_BASE + n);
}
}
}

pub fn fix_date_and_time(&mut self) {
self.sys_time = 12 * 60;
self.sys_day = 4;
self.sys_month = 7;
self.sys_year = 1776;
if self.ltx_on {
self.ltx_date();
}
let t1 = (INT_BASE + TIME_CODE - ACTIVE_BASE) as usize;
let t2 = self.sys_time;
self.eqtb[t1].set_int(t2);
let t3 = (INT_BASE + DAY_CODE - ACTIVE_BASE) as usize;
let t4 = self.sys_day;
self.eqtb[t3].set_int(t4);
let t5 = (INT_BASE + MONTH_CODE - ACTIVE_BASE) as usize;
let t6 = self.sys_month;
self.eqtb[t5].set_int(t6);
let t7 = (INT_BASE + YEAR_CODE - ACTIVE_BASE) as usize;
let t8 = self.sys_year;
self.eqtb[t7].set_int(t8);
}

pub fn begin_diagnostic(&mut self) {
self.old_setting = self.selector;
if (self.eqtb[(INT_BASE + TRACING_ONLINE_CODE - ACTIVE_BASE) as usize].int() <= 0) && (self.selector == TERM_AND_LOG) {
self.selector = self.selector - 1;
if self.history == SPOTLESS {
self.history = WARNING_ISSUED;
}
}
}

pub fn end_diagnostic(&mut self, mut blank_line: bool) {
self.print_nl(339);
if blank_line {
self.print_ln();
}
self.selector = self.old_setting;
}

pub fn print_length_param(&mut self, mut n: i32) {
match n {
0 => { // par_indent_code
self.print_esc(482);
}
1 => { // math_surround_code
self.print_esc(483);
}
2 => { // line_skip_limit_code
self.print_esc(484);
}
3 => { // hsize_code
self.print_esc(485);
}
4 => { // vsize_code
self.print_esc(486);
}
5 => { // max_depth_code
self.print_esc(487);
}
6 => { // split_max_depth_code
self.print_esc(488);
}
7 => { // box_max_depth_code
self.print_esc(489);
}
8 => { // hfuzz_code
self.print_esc(490);
}
9 => { // vfuzz_code
self.print_esc(491);
}
10 => { // delimiter_shortfall_code
self.print_esc(492);
}
11 => { // null_delimiter_space_code
self.print_esc(493);
}
12 => { // script_space_code
self.print_esc(494);
}
13 => { // pre_display_size_code
self.print_esc(495);
}
14 => { // display_width_code
self.print_esc(496);
}
15 => { // display_indent_code
self.print_esc(497);
}
16 => { // overfull_rule_code
self.print_esc(498);
}
17 => { // hang_indent_code
self.print_esc(499);
}
18 => { // h_offset_code
self.print_esc(500);
}
19 => { // v_offset_code
self.print_esc(501);
}
20 => { // emergency_stretch_code
self.print_esc(502);
}
_ => {
self.ltx_print(ASSIGN_DIMEN, DIMEN_BASE + n);
}
}
}

pub fn print_cmd_chr(&mut self, mut cmd: i32, mut chr_code: i32) {
let mut n: i32 = Default::default();
match cmd {
1 => { // left_brace
self.print(564);
self.print(chr_code);
}
2 => { // right_brace
self.print(565);
self.print(chr_code);
}
3 => { // math_shift
self.print(566);
self.print(chr_code);
}
6 => { // mac_param
self.print(567);
self.print(chr_code);
}
7 => { // sup_mark
self.print(568);
self.print(chr_code);
}
8 => { // sub_mark
self.print(569);
self.print(chr_code);
}
9 => { // endv
self.print(570);
}
10 => { // spacer
self.print(571);
self.print(chr_code);
}
11 => { // letter
self.print(572);
self.print(chr_code);
}
12 => { // other_char
self.print(573);
self.print(chr_code);
}
75 | 76 => { // assign_glue, assign_mu_glue
if chr_code < SKIP_BASE {
self.print_skip_param(chr_code - GLUE_BASE);
} else {
if chr_code < MU_SKIP_BASE {
self.print_esc(400);
self.print_int(chr_code - SKIP_BASE);
} else {
self.print_esc(401);
self.print_int(chr_code - MU_SKIP_BASE);
}
}
}
72 => { // assign_toks
if chr_code >= TOKS_BASE {
self.print_esc(412);
self.print_int(chr_code - TOKS_BASE);
} else {
match chr_code {
263457 => { // output_routine_loc
self.print_esc(403);
}
263458 => { // every_par_loc
self.print_esc(404);
}
263459 => { // every_math_loc
self.print_esc(405);
}
263460 => { // every_display_loc
self.print_esc(406);
}
263461 => { // every_hbox_loc
self.print_esc(407);
}
263462 => { // every_vbox_loc
self.print_esc(408);
}
263463 => { // every_job_loc
self.print_esc(409);
}
263464 => { // every_cr_loc
self.print_esc(410);
}
263466 => { // every_eof_loc
self.print_esc(1312);
}
263465 => { // err_help_loc
self.print_esc(411);
}
_ => {
self.ltx_print(ASSIGN_TOKS, chr_code);
}
}
}
}
73 => { // assign_int
if chr_code < COUNT_BASE {
self.print_param(chr_code - INT_BASE);
} else {
self.print_esc(480);
self.print_int(chr_code - COUNT_BASE);
}
}
74 => { // assign_dimen
if chr_code < SCALED_BASE {
self.print_length_param(chr_code - DIMEN_BASE);
} else {
self.print_esc(503);
self.print_int(chr_code - SCALED_BASE);
}
}
45 => { // accent
self.print_esc(511);
}
90 => { // advance
self.print_esc(512);
}
40 => { // after_assignment
self.print_esc(513);
}
41 => { // after_group
self.print_esc(514);
}
77 => { // assign_font_dimen
self.print_esc(522);
}
61 => { // begin_group
self.print_esc(515);
}
42 => { // break_penalty
self.print_esc(535);
}
16 => { // char_num
self.print_esc(516);
}
107 => { // cs_name
self.print_esc(507);
}
88 => { // def_font
self.print_esc(521);
}
15 => { // delim_num
self.print_esc(517);
}
92 => { // divide
self.print_esc(518);
}
67 => { // end_cs_name
self.print_esc(508);
}
62 => { // end_group
self.print_esc(519);
}
64 => { // ex_space
self.print_esc(32);
}
102 => { // expand_after
if chr_code == 0 {
self.print_esc(520);
} else {
self.print_esc(784);
}
}
32 => { // halign
self.print_esc(523);
}
36 => { // hrule
self.print_esc(524);
}
39 => { // ignore_spaces
self.print_esc(525);
}
37 => { // insert
self.print_esc(331);
}
44 => { // ital_corr
self.print_esc(47);
}
18 => { // mark
self.print_esc(356);
if chr_code > 0 {
self.print_char(115);
}
}
46 => { // math_accent
self.print_esc(526);
}
17 => { // math_char_num
self.print_esc(527);
}
54 => { // math_choice
self.print_esc(528);
}
91 => { // multiply
self.print_esc(529);
}
34 => { // no_align
self.print_esc(530);
}
65 => { // no_boundary
self.print_esc(531);
}
103 => { // no_expand
self.print_esc(532);
}
55 => { // non_script
self.print_esc(336);
}
63 => { // omit
self.print_esc(533);
}
66 => { // radical
self.print_esc(537);
}
96 => { // read_to_cs
if chr_code == 0 {
self.print_esc(538);
} else {
self.print_esc(1375);
}
}
0 => { // relax
self.print_esc(539);
}
98 => { // set_box
self.print_esc(540);
}
80 => { // set_prev_graf
self.print_esc(536);
}
84 => { // set_shape
match chr_code {
263456 => { // par_shape_loc
self.print_esc(534);
}
263727 => { // inter_line_penalties_loc
self.print_esc(1409);
}
263728 => { // club_penalties_loc
self.print_esc(1410);
}
263729 => { // widow_penalties_loc
self.print_esc(1411);
}
263730 => { // display_widow_penalties_loc
self.print_esc(1412);
}
_ => {
}
}
}
109 => { // the
if chr_code == 0 {
self.print_esc(541);
} else {
if chr_code == 1 {
self.print_esc(1350);
} else {
self.print_esc(1351);
}
}
}
71 => { // toks_register
self.print_esc(412);
if chr_code != self.size.mem_bot {
self.print_sa_num(chr_code);
}
}
38 => { // vadjust
self.print_esc(357);
}
33 => { // valign
if chr_code == 0 {
self.print_esc(542);
} else {
match chr_code {
6 => { // begin_l_code
self.print_esc(1361);
}
7 => { // end_l_code
self.print_esc(1362);
}
10 => { // begin_r_code
self.print_esc(1363);
}
_ => {
self.print_esc(1364);
}
}
}
}
56 => { // vcenter
self.print_esc(543);
}
35 => { // vrule
self.print_esc(544);
}
13 => { // par_end
self.print_esc(606);
}
104 => { // input
if chr_code == 0 {
self.print_esc(638);
} else {
if chr_code == 2 {
self.print_esc(1373);
} else {
self.print_esc(639);
}
}
}
110 => { // top_bot_mark
match chr_code % 5 {
1 => { // first_mark_code
self.print_esc(641);
}
2 => { // bot_mark_code
self.print_esc(642);
}
3 => { // split_first_mark_code
self.print_esc(643);
}
4 => { // split_bot_mark_code
self.print_esc(644);
}
_ => {
self.print_esc(640);
}
}
if chr_code >= 5 {
self.print_char(115);
}
}
89 => { // register
if (chr_code < self.size.mem_bot) || (chr_code > ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1)) {
cmd = self.mem[chr_code as usize].b0() / 16;
} else {
cmd = chr_code - self.size.mem_bot;
chr_code = 0;
}
if cmd == INT_VAL {
self.print_esc(480);
} else {
if cmd == DIMEN_VAL {
self.print_esc(503);
} else {
if cmd == GLUE_VAL {
self.print_esc(400);
} else {
self.print_esc(401);
}
}
}
if chr_code != 0 {
self.print_sa_num(chr_code);
}
}
79 => { // set_aux
if chr_code == VMODE {
self.print_esc(678);
} else {
self.print_esc(677);
}
}
82 => { // set_page_int
if chr_code == 0 {
self.print_esc(679);
} else {
if chr_code == 2 {
self.print_esc(1356);
} else {
self.print_esc(680);
}
}
}
83 => { // set_box_dimen
if chr_code == WIDTH_OFFSET {
self.print_esc(681);
} else {
if chr_code == HEIGHT_OFFSET {
self.print_esc(682);
} else {
self.print_esc(683);
}
}
}
70 => { // last_item
match chr_code {
0 => { // int_val
self.print_esc(684);
}
1 => { // dimen_val
self.print_esc(685);
}
2 => { // glue_val
self.print_esc(686);
}
4 => { // input_line_no_code
self.print_esc(687);
}
3 => { // last_node_type_code
self.print_esc(1309);
}
6 => { // etex_version_code
self.print_esc(1310);
}
7 => { // current_group_level_code
self.print_esc(1335);
}
8 => { // current_group_type_code
self.print_esc(1336);
}
9 => { // current_if_level_code
self.print_esc(1337);
}
10 => { // current_if_type_code
self.print_esc(1338);
}
11 => { // current_if_branch_code
self.print_esc(1339);
}
14 => { // font_char_wd_code
self.print_esc(1340);
}
15 => { // font_char_ht_code
self.print_esc(1341);
}
16 => { // font_char_dp_code
self.print_esc(1342);
}
17 => { // font_char_ic_code
self.print_esc(1343);
}
18 => { // par_shape_length_code
self.print_esc(1344);
}
19 => { // par_shape_indent_code
self.print_esc(1345);
}
20 => { // par_shape_dimen_code
self.print_esc(1346);
}
25 => { // etex_expr-int_val+int_val
self.print_esc(1384);
}
26 => { // etex_expr-int_val+dimen_val
self.print_esc(1385);
}
27 => { // etex_expr-int_val+glue_val
self.print_esc(1386);
}
28 => { // etex_expr-int_val+mu_val
self.print_esc(1387);
}
12 => { // glue_stretch_order_code
self.print_esc(1392);
}
13 => { // glue_shrink_order_code
self.print_esc(1393);
}
21 => { // glue_stretch_code
self.print_esc(1394);
}
22 => { // glue_shrink_code
self.print_esc(1395);
}
23 => { // mu_to_glue_code
self.print_esc(1396);
}
24 => { // glue_to_mu_code
self.print_esc(1397);
}
5 => { // badness_code
self.print_esc(688);
}
_ => {
self.ltx_print(LAST_ITEM, chr_code);
}
}
}
108 => { // convert
match chr_code {
0 => { // number_code
self.print_esc(744);
}
1 => { // roman_numeral_code
self.print_esc(745);
}
2 => { // string_code
self.print_esc(746);
}
3 => { // meaning_code
self.print_esc(747);
}
4 => { // font_name_code
self.print_esc(748);
}
5 => { // etex_revision_code
self.print_esc(750);
}
6 => { // job_name_code
self.print_esc(749);
}
_ => {
self.ltx_print(CONVERT, chr_code);
}
}
}
105 => { // if_test
if chr_code >= UNLESS_CODE {
self.print_esc(784);
}
match chr_code % UNLESS_CODE {
1 => { // if_cat_code
self.print_esc(768);
}
2 => { // if_int_code
self.print_esc(769);
}
3 => { // if_dim_code
self.print_esc(770);
}
4 => { // if_odd_code
self.print_esc(771);
}
5 => { // if_vmode_code
self.print_esc(772);
}
6 => { // if_hmode_code
self.print_esc(773);
}
7 => { // if_mmode_code
self.print_esc(774);
}
8 => { // if_inner_code
self.print_esc(775);
}
9 => { // if_void_code
self.print_esc(776);
}
10 => { // if_hbox_code
self.print_esc(777);
}
11 => { // if_vbox_code
self.print_esc(778);
}
12 => { // ifx_code
self.print_esc(779);
}
13 => { // if_eof_code
self.print_esc(780);
}
14 => { // if_true_code
self.print_esc(781);
}
15 => { // if_false_code
self.print_esc(782);
}
16 => { // if_case_code
self.print_esc(783);
}
17 => { // if_def_code
self.print_esc(1376);
}
18 => { // if_cs_code
self.print_esc(1377);
}
19 => { // if_font_char_code
self.print_esc(1378);
}
0 => { // if_char_code
self.print_esc(767);
}
_ => {
self.ltx_print(IF_TEST, chr_code % UNLESS_CODE);
}
}
}
106 => { // fi_or_else
if chr_code == FI_CODE {
self.print_esc(785);
} else {
if chr_code == OR_CODE {
self.print_esc(786);
} else {
self.print_esc(787);
}
}
}
4 => { // tab_mark
if chr_code == SPAN_CODE {
self.print_esc(910);
} else {
self.print(914);
self.print(chr_code);
}
}
5 => { // car_ret
if chr_code == CR_CODE {
self.print_esc(911);
} else {
self.print_esc(912);
}
}
81 => { // set_page_dimen
match chr_code {
0 => { // 0
self.print_esc(982);
}
1 => { // 1
self.print_esc(983);
}
2 => { // 2
self.print_esc(984);
}
3 => { // 3
self.print_esc(985);
}
4 => { // 4
self.print_esc(986);
}
5 => { // 5
self.print_esc(987);
}
6 => { // 6
self.print_esc(988);
}
_ => {
self.print_esc(989);
}
}
}
14 => { // stop
if chr_code == 1 {
self.print_esc(1037);
} else {
self.print_esc(346);
}
}
26 => { // hskip
match chr_code {
4 => { // skip_code
self.print_esc(1038);
}
0 => { // fil_code
self.print_esc(1039);
}
1 => { // fill_code
self.print_esc(1040);
}
2 => { // ss_code
self.print_esc(1041);
}
_ => {
self.print_esc(1042);
}
}
}
27 => { // vskip
match chr_code {
4 => { // skip_code
self.print_esc(1043);
}
0 => { // fil_code
self.print_esc(1044);
}
1 => { // fill_code
self.print_esc(1045);
}
2 => { // ss_code
self.print_esc(1046);
}
_ => {
self.print_esc(1047);
}
}
}
28 => { // mskip
self.print_esc(337);
}
29 => { // kern
self.print_esc(341);
}
30 => { // mkern
self.print_esc(345);
}
21 => { // hmove
if chr_code == 1 {
self.print_esc(1065);
} else {
self.print_esc(1066);
}
}
22 => { // vmove
if chr_code == 1 {
self.print_esc(1067);
} else {
self.print_esc(1068);
}
}
20 => { // make_box
match chr_code {
0 => { // box_code
self.print_esc(414);
}
1 => { // copy_code
self.print_esc(1069);
}
2 => { // last_box_code
self.print_esc(1070);
}
3 => { // vsplit_code
self.print_esc(977);
}
4 => { // vtop_code
self.print_esc(1071);
}
5 => { // vtop_code+vmode
self.print_esc(979);
}
_ => {
self.print_esc(1072);
}
}
}
31 => { // leader_ship
if chr_code == A_LEADERS {
self.print_esc(1074);
} else {
if chr_code == C_LEADERS {
self.print_esc(1075);
} else {
if chr_code == X_LEADERS {
self.print_esc(1076);
} else {
self.print_esc(1073);
}
}
}
}
43 => { // start_par
if chr_code == 0 {
self.print_esc(1093);
} else {
self.print_esc(1092);
}
}
25 => { // remove_item
if chr_code == GLUE_NODE {
self.print_esc(1104);
} else {
if chr_code == KERN_NODE {
self.print_esc(1103);
} else {
self.print_esc(1102);
}
}
}
23 => { // un_hbox
if chr_code == COPY_CODE {
self.print_esc(1106);
} else {
self.print_esc(1105);
}
}
24 => { // un_vbox
if chr_code == COPY_CODE {
self.print_esc(1108);
} else {
if chr_code == LAST_BOX_CODE {
self.print_esc(1407);
} else {
if chr_code == VSPLIT_CODE {
self.print_esc(1408);
} else {
self.print_esc(1107);
}
}
}
}
47 => { // discretionary
if chr_code == 1 {
self.print_esc(45);
} else {
self.print_esc(354);
}
}
48 => { // eq_no
if chr_code == 1 {
self.print_esc(1140);
} else {
self.print_esc(1139);
}
}
50 => { // math_comp
match chr_code {
16 => { // ord_noad
self.print_esc(877);
}
17 => { // op_noad
self.print_esc(878);
}
18 => { // bin_noad
self.print_esc(879);
}
19 => { // rel_noad
self.print_esc(880);
}
20 => { // open_noad
self.print_esc(881);
}
21 => { // close_noad
self.print_esc(882);
}
22 => { // punct_noad
self.print_esc(883);
}
23 => { // inner_noad
self.print_esc(884);
}
26 => { // under_noad
self.print_esc(886);
}
_ => {
self.print_esc(885);
}
}
}
51 => { // limit_switch
if chr_code == LIMITS {
self.print_esc(890);
} else {
if chr_code == NO_LIMITS {
self.print_esc(891);
} else {
self.print_esc(1141);
}
}
}
53 => { // math_style
self.print_style(chr_code);
}
52 => { // above
match chr_code {
1 => { // over_code
self.print_esc(1160);
}
2 => { // atop_code
self.print_esc(1161);
}
3 => { // delimited_code+above_code
self.print_esc(1162);
}
4 => { // delimited_code+over_code
self.print_esc(1163);
}
5 => { // delimited_code+atop_code
self.print_esc(1164);
}
_ => {
self.print_esc(1159);
}
}
}
49 => { // left_right
if chr_code == LEFT_NOAD {
self.print_esc(887);
} else {
if chr_code == 1 {
self.print_esc(889);
} else {
self.print_esc(888);
}
}
}
93 => { // prefix
if chr_code == 1 {
self.print_esc(1184);
} else {
if chr_code == 2 {
self.print_esc(1185);
} else {
if chr_code == 8 {
self.print_esc(1198);
} else {
self.print_esc(1186);
}
}
}
}
97 => { // def
if chr_code == 0 {
self.print_esc(1187);
} else {
if chr_code == 1 {
self.print_esc(1188);
} else {
if chr_code == 2 {
self.print_esc(1189);
} else {
self.print_esc(1190);
}
}
}
}
94 => { // let
if chr_code != NORMAL {
self.print_esc(1208);
} else {
self.print_esc(1207);
}
}
95 => { // shorthand_def
match chr_code {
0 => { // char_def_code
self.print_esc(1209);
}
1 => { // math_char_def_code
self.print_esc(1210);
}
2 => { // count_def_code
self.print_esc(1211);
}
3 => { // dimen_def_code
self.print_esc(1212);
}
4 => { // skip_def_code
self.print_esc(1213);
}
5 => { // mu_skip_def_code
self.print_esc(1214);
}
_ => {
self.print_esc(1215);
}
}
}
68 => { // char_given
self.print_esc(516);
self.print_hex(chr_code);
}
69 => { // math_given
self.print_esc(527);
self.print_hex(chr_code);
}
85 => { // def_code
if chr_code == CAT_CODE_BASE {
self.print_esc(420);
} else {
if chr_code == MATH_CODE_BASE {
self.print_esc(424);
} else {
if chr_code == LC_CODE_BASE {
self.print_esc(421);
} else {
if chr_code == UC_CODE_BASE {
self.print_esc(422);
} else {
if chr_code == SF_CODE_BASE {
self.print_esc(423);
} else {
self.print_esc(481);
}
}
}
}
}
}
86 => { // def_family
self.print_size(chr_code - MATH_FONT_BASE);
}
99 => { // hyph_data
if chr_code == 1 {
self.print_esc(965);
} else {
self.print_esc(953);
}
}
78 => { // assign_font_int
if chr_code >= LTX_BASE {
self.ltx_print(cmd, chr_code);
} else {
if chr_code == 0 {
self.print_esc(1233);
} else {
self.print_esc(1234);
}
}
}
87 => { // set_font
self.print(1242);
self.slow_print(self.font_name[(chr_code - FONT_BASE) as usize]);
if self.font_size[(chr_code - FONT_BASE) as usize] != self.font_dsize[(chr_code - FONT_BASE) as usize] {
self.print(751);
self.print_scaled(self.font_size[(chr_code - FONT_BASE) as usize]);
self.print(402);
}
}
100 => { // set_interaction
match chr_code {
0 => { // batch_mode
self.print_esc(275);
}
1 => { // nonstop_mode
self.print_esc(276);
}
2 => { // scroll_mode
self.print_esc(277);
}
_ => {
self.print_esc(1243);
}
}
}
60 => { // in_stream
if chr_code == 0 {
self.print_esc(1245);
} else {
self.print_esc(1244);
}
}
58 => { // message
if chr_code == 0 {
self.print_esc(1246);
} else {
self.print_esc(1247);
}
}
57 => { // case_shift
if chr_code == LC_CODE_BASE {
self.print_esc(1253);
} else {
self.print_esc(1254);
}
}
19 => { // xray
match chr_code {
1 => { // show_box_code
self.print_esc(1256);
}
2 => { // show_the_code
self.print_esc(1257);
}
3 => { // show_lists_code
self.print_esc(1258);
}
4 => { // show_groups
self.print_esc(1347);
}
5 => { // show_tokens
self.print_esc(1349);
}
6 => { // show_ifs
self.print_esc(1352);
}
_ => {
self.print_esc(1255);
}
}
}
101 => { // undefined_cs
self.print(1265);
}
111 | 112 | 113 | 114 => { // call, long_call, outer_call, long_outer_call
n = cmd - CALL;
if self.mem[self.mem[chr_code as usize].rh() as usize].lh() == PROTECTED_TOKEN {
n = n + 4;
}
if ((n / 4) & 1 != 0) {
self.print_esc(1198);
}
if (n & 1 != 0) {
self.print_esc(1184);
}
if ((n / 2) & 1 != 0) {
self.print_esc(1185);
}
if n > 0 {
self.print_char(32);
}
self.print(1266);
}
115 => { // end_template
self.print_esc(1267);
}
59 => { // extension
match chr_code {
0 => { // open_node
self.print_esc(1299);
}
1 => { // write_node
self.print_esc(603);
}
2 => { // close_node
self.print_esc(1300);
}
3 => { // special_node
self.print_esc(1301);
}
4 => { // immediate_code
self.print_esc(1302);
}
5 => { // set_language_code
self.print_esc(1303);
}
_ => {
self.ltx_print(EXTENSION, chr_code);
}
}
}
_ => {
self.print(574);
}
}
}

pub fn show_eqtb(&mut self, mut n: i32) {
if n < ACTIVE_BASE {
self.print_char(63);
} else {
if n < GLUE_BASE {
self.sprint_cs(n);
self.print_char(61);
self.print_cmd_chr(self.eqtb[(n - ACTIVE_BASE) as usize].b0(), self.eqtb[(n - ACTIVE_BASE) as usize].rh());
if self.eqtb[(n - ACTIVE_BASE) as usize].b0() >= CALL {
self.print_char(58);
self.show_token_list(self.mem[self.eqtb[(n - ACTIVE_BASE) as usize].rh() as usize].rh(), 0, 32);
}
} else {
if n < LOCAL_BASE {
if n < SKIP_BASE {
self.print_skip_param(n - GLUE_BASE);
self.print_char(61);
if n < (GLUE_BASE + THIN_MU_SKIP_CODE) {
self.print_spec(self.eqtb[(n - ACTIVE_BASE) as usize].rh(), 402);
} else {
self.print_spec(self.eqtb[(n - ACTIVE_BASE) as usize].rh(), 338);
}
} else {
if n < MU_SKIP_BASE {
self.print_esc(400);
self.print_int(n - SKIP_BASE);
self.print_char(61);
self.print_spec(self.eqtb[(n - ACTIVE_BASE) as usize].rh(), 402);
} else {
self.print_esc(401);
self.print_int(n - MU_SKIP_BASE);
self.print_char(61);
self.print_spec(self.eqtb[(n - ACTIVE_BASE) as usize].rh(), 338);
}
}
} else {
if n < INT_BASE {
if (n == PAR_SHAPE_LOC) || ((n >= ETEX_PEN_BASE) && (n < ETEX_PENS)) {
self.print_cmd_chr(SET_SHAPE, n);
self.print_char(61);
if self.eqtb[(n - ACTIVE_BASE) as usize].rh() == 0 {
self.print_char(48);
} else {
if n > PAR_SHAPE_LOC {
self.print_int(self.mem[(self.eqtb[(n - ACTIVE_BASE) as usize].rh() + 1) as usize].int());
self.print_char(32);
self.print_int(self.mem[((self.eqtb[(n - ACTIVE_BASE) as usize].rh() + 1) + 1) as usize].int());
if self.mem[(self.eqtb[(n - ACTIVE_BASE) as usize].rh() + 1) as usize].int() > 1 {
self.print_esc(413);
}
} else {
self.print_int(self.mem[self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() as usize].lh());
}
}
} else {
if n < TOKS_BASE {
self.print_cmd_chr(ASSIGN_TOKS, n);
self.print_char(61);
if self.eqtb[(n - ACTIVE_BASE) as usize].rh() != 0 {
self.show_token_list(self.mem[self.eqtb[(n - ACTIVE_BASE) as usize].rh() as usize].rh(), 0, 32);
}
} else {
if n < BOX_BASE {
self.print_esc(412);
self.print_int(n - TOKS_BASE);
self.print_char(61);
if self.eqtb[(n - ACTIVE_BASE) as usize].rh() != 0 {
self.show_token_list(self.mem[self.eqtb[(n - ACTIVE_BASE) as usize].rh() as usize].rh(), 0, 32);
}
} else {
if n < CUR_FONT_LOC {
self.print_esc(414);
self.print_int(n - BOX_BASE);
self.print_char(61);
if self.eqtb[(n - ACTIVE_BASE) as usize].rh() == 0 {
self.print(415);
} else {
self.depth_threshold = 0;
self.breadth_max = 1;
self.show_node_list(self.eqtb[(n - ACTIVE_BASE) as usize].rh());
}
} else {
if n < CAT_CODE_BASE {
if n == CUR_FONT_LOC {
self.print(416);
} else {
if n < (MATH_FONT_BASE + 16) {
self.print_esc(417);
self.print_int(n - MATH_FONT_BASE);
} else {
if n < (MATH_FONT_BASE + 32) {
self.print_esc(418);
self.print_int((n - MATH_FONT_BASE) - 16);
} else {
self.print_esc(419);
self.print_int((n - MATH_FONT_BASE) - 32);
}
}
}
self.print_char(61);
self.print_esc(self.hash[(FONT_ID_BASE + self.eqtb[(n - ACTIVE_BASE) as usize].rh() - HASH_BASE) as usize].rh());
} else {
if n < MATH_CODE_BASE {
if n < LC_CODE_BASE {
self.print_esc(420);
self.print_int(n - CAT_CODE_BASE);
} else {
if n < UC_CODE_BASE {
self.print_esc(421);
self.print_int(n - LC_CODE_BASE);
} else {
if n < SF_CODE_BASE {
self.print_esc(422);
self.print_int(n - UC_CODE_BASE);
} else {
self.print_esc(423);
self.print_int(n - SF_CODE_BASE);
}
}
}
self.print_char(61);
self.print_int(self.eqtb[(n - ACTIVE_BASE) as usize].rh());
} else {
self.print_esc(424);
self.print_int(n - MATH_CODE_BASE);
self.print_char(61);
self.print_int(self.eqtb[(n - ACTIVE_BASE) as usize].rh() - 0);
}
}
}
}
}
}
} else {
if n < DIMEN_BASE {
if n < COUNT_BASE {
self.print_param(n - INT_BASE);
} else {
if n < DEL_CODE_BASE {
self.print_esc(480);
self.print_int(n - COUNT_BASE);
} else {
self.print_esc(481);
self.print_int(n - DEL_CODE_BASE);
}
}
self.print_char(61);
self.print_int(self.eqtb[(n - ACTIVE_BASE) as usize].int());
} else {
if n <= EQTB_SIZE {
if n < SCALED_BASE {
self.print_length_param(n - DIMEN_BASE);
} else {
self.print_esc(503);
self.print_int(n - SCALED_BASE);
}
self.print_char(61);
self.print_scaled(self.eqtb[(n - ACTIVE_BASE) as usize].int());
self.print(402);
} else {
self.print_char(63);
}
}
}
}
}
}
}

pub fn id_lookup(&mut self, mut j: i32, mut l: i32) -> i32 {
let mut result: i32 = Default::default();
let mut h: i32 = Default::default();
let mut d: i32 = Default::default();
let mut p: i32 = Default::default();
let mut k: i32 = Default::default();
h = i32::from(self.buffer[j as usize]);
for t2 in j + 1..=(j + l) - 1 { k = t2;
h = (h + h) + i32::from(self.buffer[k as usize]);
while h >= HASH_PRIME {
h = h - HASH_PRIME;
}
}
p = h + HASH_BASE;
'found_on1: {
loop {
if self.hash[(p - HASH_BASE) as usize].rh() > 0 {
if (self.str_start[(self.hash[(p - HASH_BASE) as usize].rh() + 1) as usize] - self.str_start[self.hash[(p - HASH_BASE) as usize].rh() as usize]) == l {
if self.str_eq_buf(self.hash[(p - HASH_BASE) as usize].rh(), j) {
break 'found_on1;
}
}
}
if self.hash[(p - HASH_BASE) as usize].lh() == 0 {
if self.no_new_control_sequence {
p = UNDEFINED_CONTROL_SEQUENCE;
} else {
if self.hash[(p - HASH_BASE) as usize].rh() > 0 {
loop {
if self.hash_used == HASH_BASE {
self.overflow(506, HASH_SIZE);
}
self.hash_used = self.hash_used - 1;
if self.hash[(self.hash_used - HASH_BASE) as usize].rh() == 0 { break; } }
let t3 = (p - HASH_BASE) as usize;
let t4 = self.hash_used;
self.hash[t3].set_lh(t4);
p = self.hash_used;
}
if (self.pool_ptr + l) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
d = self.pool_ptr - self.str_start[self.str_ptr as usize];
while self.pool_ptr > self.str_start[self.str_ptr as usize] {
self.pool_ptr = self.pool_ptr - 1;
let t5 = (self.pool_ptr + l) as usize;
let t6 = self.str_pool[self.pool_ptr as usize];
self.str_pool[t5] = t6;
}
for t7 in j..=(j + l) - 1 { k = t7;
let t8 = self.pool_ptr as usize;
let t9 = self.buffer[k as usize];
self.str_pool[t8] = t9;
self.pool_ptr = self.pool_ptr + 1;
}
let t10 = self.make_string();
let t11 = (p - HASH_BASE) as usize;
self.hash[t11].set_rh(t10);
self.pool_ptr = self.pool_ptr + d;
self.cs_count = self.cs_count + 1;
}
break 'found_on1;
}
p = self.hash[(p - HASH_BASE) as usize].lh();
}
}
result = p;
result }

pub fn primitive(&mut self, mut s: i32, mut c: i32, mut o: i32) {
let mut k: i32 = Default::default();
let mut j: i32 = Default::default();
let mut l: i32 = Default::default();
if s < 256 {
self.cur_val = s + SINGLE_BASE;
} else {
k = self.str_start[s as usize];
l = self.str_start[(s + 1) as usize] - k;
if (self.first + l) > (self.size.buf_size + 1) {
self.overflow(257, self.size.buf_size);
}
for t1 in 0..=l - 1 { j = t1;
let t2 = (self.first + j) as usize;
let t3 = self.str_pool[(k + j) as usize];
self.buffer[t2] = t3;
}
self.cur_val = self.id_lookup(self.first, l);
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
let t4 = (self.cur_val - HASH_BASE) as usize;
self.hash[t4].set_rh(s);
}
let t5 = (self.cur_val - ACTIVE_BASE) as usize;
self.eqtb[t5].set_b1(LEVEL_ONE);
let t6 = (self.cur_val - ACTIVE_BASE) as usize;
self.eqtb[t6].set_b0(c);
let t7 = (self.cur_val - ACTIVE_BASE) as usize;
self.eqtb[t7].set_rh(o);
}

pub fn restore_trace(&mut self, mut p: i32, mut s: i32) {
self.begin_diagnostic();
self.print_char(123);
self.print(s);
self.print_char(32);
self.show_eqtb(p);
self.print_char(125);
self.end_diagnostic(false);
}

pub fn print_group(&mut self, mut e: bool) {
'exit_on1: {
match self.cur_group {
0 => { // bottom_level
self.print(1322);
break 'exit_on1;
}
1 | 14 => { // simple_group, semi_simple_group
if self.cur_group == SEMI_SIMPLE_GROUP {
self.print(1323);
}
self.print(1324);
}
2 | 3 => { // hbox_group, adjusted_hbox_group
if self.cur_group == ADJUSTED_HBOX_GROUP {
self.print(1325);
}
self.print(1072);
}
4 => { // vbox_group
self.print(979);
}
5 => { // vtop_group
self.print(1071);
}
6 | 7 => { // align_group, no_align_group
if self.cur_group == NO_ALIGN_GROUP {
self.print(1326);
}
self.print(1327);
}
8 => { // output_group
self.print(403);
}
10 => { // disc_group
self.print(1328);
}
11 => { // insert_group
self.print(331);
}
12 => { // vcenter_group
self.print(543);
}
9 | 13 | 15 | 16 => { // math_group, math_choice_group, math_shift_group, math_left_group
self.print(348);
if self.cur_group == MATH_CHOICE_GROUP {
self.print(1329);
} else {
if self.cur_group == MATH_SHIFT_GROUP {
self.print(1330);
} else {
if self.cur_group == MATH_LEFT_GROUP {
self.print(1331);
}
}
}
}
_ => {
}
}
self.print(1332);
self.print_int(self.cur_level - MIN_QUARTERWORD);
self.print_char(41);
if self.save_stack[(self.save_ptr + (-1)) as usize].int() != 0 {
if e {
self.print(369);
} else {
self.print(267);
}
self.print_int(self.save_stack[(self.save_ptr + (-1)) as usize].int());
}
}
}

pub fn group_trace(&mut self, mut e: bool) {
self.begin_diagnostic();
self.print_char(123);
if e {
self.print(1333);
} else {
self.print(1334);
}
self.print_group(e);
self.print_char(125);
self.end_diagnostic(false);
}

pub fn pseudo_input(&mut self) -> bool {
let mut result: bool = Default::default();
let mut p: i32 = Default::default();
let mut sz: i32 = Default::default();
let mut w: Word = Default::default();
let mut r: i32 = Default::default();
self.last = self.first;
p = self.mem[self.pseudo_files as usize].lh();
if p == 0 {
result = false;
} else {
let t1 = self.pseudo_files as usize;
let t2 = self.mem[p as usize].rh();
self.mem[t1].set_lh(t2);
sz = self.mem[p as usize].lh() - 0;
if ((4 * sz) - 3) >= (self.size.buf_size - self.last) {
if self.format_ident == 0 {
self.write_text(Stream::TermOut, "Buffer size exceeded!");
self.write_byte(Stream::TermOut, b'\n');
self.leave(); // to final_end
} else {
self.cur_input.loc_field = self.first;
self.cur_input.limit_field = self.last - 1;
self.overflow(257, self.size.buf_size);
}
}
self.last = self.first;
for t3 in p + 1..=(p + sz) - 1 { r = t3;
w = self.mem[r as usize];
let t4 = self.last as usize;
let t5 = (w.b0()) as u8;
self.buffer[t4] = t5;
let t6 = (self.last + 1) as usize;
let t7 = (w.b1()) as u8;
self.buffer[t6] = t7;
let t8 = (self.last + 2) as usize;
let t9 = (w.b2()) as u8;
self.buffer[t8] = t9;
let t10 = (self.last + 3) as usize;
let t11 = (w.b3()) as u8;
self.buffer[t10] = t11;
self.last = self.last + 4;
}
if self.last >= self.max_buf_stack {
self.max_buf_stack = self.last + 1;
}
while (self.last > self.first) && (i32::from(self.buffer[(self.last - 1) as usize]) == 32) {
self.last = self.last - 1;
}
self.free_node(p, sz);
result = true;
}
result }

pub fn pseudo_close(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
p = self.mem[self.pseudo_files as usize].rh();
q = self.mem[self.pseudo_files as usize].lh();
let t1 = self.pseudo_files as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = self.pseudo_files;
self.dyn_used = self.dyn_used - 1;
self.pseudo_files = p;
while q != 0 {
p = q;
q = self.mem[p as usize].rh();
self.free_node(p, self.mem[p as usize].lh() - 0);
}
}

pub fn group_warning(&mut self) {
let mut i: i32 = Default::default();
let mut w: bool = Default::default();
self.base_ptr = self.input_ptr;
let t1 = self.base_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
i = self.in_open;
w = false;
while (self.grp_stack[i as usize] == self.cur_boundary) && (i > 0) {
if self.eqtb[(INT_BASE + TRACING_NESTING_CODE - ACTIVE_BASE) as usize].int() > 0 {
while (self.input_stack[self.base_ptr as usize].state_field == TOKEN_LIST) || (self.input_stack[self.base_ptr as usize].index_field > i) {
self.base_ptr = self.base_ptr - 1;
}
if self.input_stack[self.base_ptr as usize].name_field > 17 {
w = true;
}
}
let t3 = i as usize;
let t4 = self.save_stack[self.save_ptr as usize].rh();
self.grp_stack[t3] = t4;
i = i - 1;
}
if w {
self.print_nl(1380);
self.print_group(true);
self.print(1381);
self.print_ln();
if self.eqtb[(INT_BASE + TRACING_NESTING_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.show_context();
}
if self.history == SPOTLESS {
self.history = WARNING_ISSUED;
}
}
}

pub fn if_warning(&mut self) {
let mut i: i32 = Default::default();
let mut w: bool = Default::default();
self.base_ptr = self.input_ptr;
let t1 = self.base_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
i = self.in_open;
w = false;
while self.if_stack[i as usize] == self.cond_ptr {
if self.eqtb[(INT_BASE + TRACING_NESTING_CODE - ACTIVE_BASE) as usize].int() > 0 {
while (self.input_stack[self.base_ptr as usize].state_field == TOKEN_LIST) || (self.input_stack[self.base_ptr as usize].index_field > i) {
self.base_ptr = self.base_ptr - 1;
}
if self.input_stack[self.base_ptr as usize].name_field > 17 {
w = true;
}
}
let t3 = i as usize;
let t4 = self.mem[self.cond_ptr as usize].rh();
self.if_stack[t3] = t4;
i = i - 1;
}
if w {
self.print_nl(1380);
self.print_cmd_chr(IF_TEST, self.cur_if);
if self.if_line != 0 {
self.print(1353);
self.print_int(self.if_line);
}
self.print(1381);
self.print_ln();
if self.eqtb[(INT_BASE + TRACING_NESTING_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.show_context();
}
if self.history == SPOTLESS {
self.history = WARNING_ISSUED;
}
}
}

pub fn file_warning(&mut self) {
let mut p: i32 = Default::default();
let mut l: i32 = Default::default();
let mut c: i32 = Default::default();
let mut i: i32 = Default::default();
p = self.save_ptr;
l = self.cur_level;
c = self.cur_group;
self.save_ptr = self.cur_boundary;
while self.grp_stack[self.in_open as usize] != self.save_ptr {
self.cur_level = self.cur_level - 1;
self.print_nl(1382);
self.print_group(true);
self.print(1383);
self.cur_group = self.save_stack[self.save_ptr as usize].b1();
self.save_ptr = self.save_stack[self.save_ptr as usize].rh();
}
self.save_ptr = p;
self.cur_level = l;
self.cur_group = c;
p = self.cond_ptr;
l = self.if_limit;
c = self.cur_if;
i = self.if_line;
while self.if_stack[self.in_open as usize] != self.cond_ptr {
self.print_nl(1382);
self.print_cmd_chr(IF_TEST, self.cur_if);
if self.if_limit == FI_CODE {
self.print_esc(787);
}
if self.if_line != 0 {
self.print(1353);
self.print_int(self.if_line);
}
self.print(1383);
self.if_line = self.mem[(self.cond_ptr + 1) as usize].int();
self.cur_if = self.mem[self.cond_ptr as usize].b1();
self.if_limit = self.mem[self.cond_ptr as usize].b0();
self.cond_ptr = self.mem[self.cond_ptr as usize].rh();
}
self.cond_ptr = p;
self.if_limit = l;
self.cur_if = c;
self.if_line = i;
self.print_ln();
if self.eqtb[(INT_BASE + TRACING_NESTING_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.show_context();
}
if self.history == SPOTLESS {
self.history = WARNING_ISSUED;
}
}

pub fn delete_sa_ref(&mut self, mut q: i32) {
let mut p: i32 = Default::default();
let mut i: i32 = Default::default();
let mut s: i32 = Default::default();
let t2 = (q + 1) as usize;
let t3 = self.mem[(q + 1) as usize].lh() - 1;
self.mem[t2].set_lh(t3);
'exit_on1: {
if self.mem[(q + 1) as usize].lh() != 0 {
break 'exit_on1;
}
if self.mem[q as usize].b0() < DIMEN_VAL_LIMIT {
if self.mem[(q + 2) as usize].int() == 0 {
s = WORD_NODE_SIZE;
} else {
break 'exit_on1;
}
} else {
if self.mem[q as usize].b0() < MU_VAL_LIMIT {
if self.mem[(q + 1) as usize].rh() == self.size.mem_bot {
self.delete_glue_ref(self.size.mem_bot);
} else {
break 'exit_on1;
}
} else {
if self.mem[(q + 1) as usize].rh() != 0 {
break 'exit_on1;
}
}
s = POINTER_NODE_SIZE;
}
loop {
i = self.mem[q as usize].b0() % 16;
p = q;
q = self.mem[p as usize].rh();
self.free_node(p, s);
if q == 0 {
self.sa_root[(i - INT_VAL) as usize] = 0;
break 'exit_on1;
}
if (i & 1 != 0) {
self.mem[((q + (i / 2)) + 1) as usize].set_rh(0);
} else {
self.mem[((q + (i / 2)) + 1) as usize].set_lh(0);
}
let t7 = q as usize;
let t8 = self.mem[q as usize].b1() - 1;
self.mem[t7].set_b1(t8);
s = INDEX_NODE_SIZE;
if self.mem[q as usize].b1() > 0 { break; } }
}
}

pub fn show_sa(&mut self, mut p: i32, mut s: i32) {
let mut t: i32 = Default::default();
self.begin_diagnostic();
self.print_char(123);
self.print(s);
self.print_char(32);
if p == 0 {
self.print_char(63);
} else {
t = self.mem[p as usize].b0() / 16;
if t < 4 {
self.print_cmd_chr(REGISTER, p);
} else {
if t == 4 {
self.print_esc(414);
self.print_sa_num(p);
} else {
if t == TOK_VAL {
self.print_cmd_chr(TOKS_REGISTER, p);
} else {
self.print_char(63);
}
}
}
self.print_char(61);
if t == INT_VAL {
self.print_int(self.mem[(p + 2) as usize].int());
} else {
if t == DIMEN_VAL {
self.print_scaled(self.mem[(p + 2) as usize].int());
self.print(402);
} else {
p = self.mem[(p + 1) as usize].rh();
if t == GLUE_VAL {
self.print_spec(p, 402);
} else {
if t == MU_VAL {
self.print_spec(p, 338);
} else {
if t == 4 {
if p == 0 {
self.print(415);
} else {
self.depth_threshold = 0;
self.breadth_max = 1;
self.show_node_list(p);
}
} else {
if t == TOK_VAL {
if p != 0 {
self.show_token_list(self.mem[p as usize].rh(), 0, 32);
}
} else {
self.print_char(63);
}
}
}
}
}
}
}
self.print_char(125);
self.end_diagnostic(false);
}

pub fn sa_save(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut i: i32 = Default::default();
if self.cur_level != self.sa_level {
if self.save_ptr > self.max_save_stack {
self.max_save_stack = self.save_ptr;
if self.max_save_stack > (self.size.save_size - 7) {
self.overflow(545, self.size.save_size);
}
}
let t1 = self.save_ptr as usize;
self.save_stack[t1].set_b0(RESTORE_SA);
let t2 = self.save_ptr as usize;
let t3 = self.sa_level;
self.save_stack[t2].set_b1(t3);
let t4 = self.save_ptr as usize;
let t5 = self.sa_chain;
self.save_stack[t4].set_rh(t5);
self.save_ptr = self.save_ptr + 1;
self.sa_chain = 0;
self.sa_level = self.cur_level;
}
i = self.mem[p as usize].b0();
if i < DIMEN_VAL_LIMIT {
if self.mem[(p + 2) as usize].int() == 0 {
q = self.get_node(POINTER_NODE_SIZE);
i = TOK_VAL_LIMIT;
} else {
q = self.get_node(WORD_NODE_SIZE);
let t6 = (q + 2) as usize;
let t7 = self.mem[(p + 2) as usize].int();
self.mem[t6].set_int(t7);
}
self.mem[(q + 1) as usize].set_rh(0);
} else {
q = self.get_node(POINTER_NODE_SIZE);
let t9 = (q + 1) as usize;
let t10 = self.mem[(p + 1) as usize].rh();
self.mem[t9].set_rh(t10);
}
self.mem[(q + 1) as usize].set_lh(p);
self.mem[q as usize].set_b0(i);
let t13 = q as usize;
let t14 = self.mem[p as usize].b1();
self.mem[t13].set_b1(t14);
let t15 = q as usize;
let t16 = self.sa_chain;
self.mem[t15].set_rh(t16);
self.sa_chain = q;
let t17 = (p + 1) as usize;
let t18 = self.mem[(p + 1) as usize].lh() + 1;
self.mem[t17].set_lh(t18);
}

pub fn sa_destroy(&mut self, mut p: i32) {
if self.mem[p as usize].b0() < MU_VAL_LIMIT {
self.delete_glue_ref(self.mem[(p + 1) as usize].rh());
} else {
if self.mem[(p + 1) as usize].rh() != 0 {
if self.mem[p as usize].b0() < BOX_VAL_LIMIT {
self.flush_node_list(self.mem[(p + 1) as usize].rh());
} else {
self.delete_token_ref(self.mem[(p + 1) as usize].rh());
}
}
}
}

pub fn sa_def(&mut self, mut p: i32, mut e: i32) {
let t1 = (p + 1) as usize;
let t2 = self.mem[(p + 1) as usize].lh() + 1;
self.mem[t1].set_lh(t2);
if self.mem[(p + 1) as usize].rh() == e {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 547);
}
self.sa_destroy(p);
} else {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 548);
}
if self.mem[p as usize].b1() == self.cur_level {
self.sa_destroy(p);
} else {
self.sa_save(p);
}
let t3 = p as usize;
let t4 = self.cur_level;
self.mem[t3].set_b1(t4);
self.mem[(p + 1) as usize].set_rh(e);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 549);
}
}
self.delete_sa_ref(p);
}

pub fn sa_w_def(&mut self, mut p: i32, mut w: i32) {
let t1 = (p + 1) as usize;
let t2 = self.mem[(p + 1) as usize].lh() + 1;
self.mem[t1].set_lh(t2);
if self.mem[(p + 2) as usize].int() == w {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 547);
}
} else {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 548);
}
if self.mem[p as usize].b1() != self.cur_level {
self.sa_save(p);
}
let t3 = p as usize;
let t4 = self.cur_level;
self.mem[t3].set_b1(t4);
self.mem[(p + 2) as usize].set_int(w);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 549);
}
}
self.delete_sa_ref(p);
}

pub fn gsa_def(&mut self, mut p: i32, mut e: i32) {
let t1 = (p + 1) as usize;
let t2 = self.mem[(p + 1) as usize].lh() + 1;
self.mem[t1].set_lh(t2);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 550);
}
self.sa_destroy(p);
self.mem[p as usize].set_b1(LEVEL_ONE);
self.mem[(p + 1) as usize].set_rh(e);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 549);
}
self.delete_sa_ref(p);
}

pub fn gsa_w_def(&mut self, mut p: i32, mut w: i32) {
let t1 = (p + 1) as usize;
let t2 = self.mem[(p + 1) as usize].lh() + 1;
self.mem[t1].set_lh(t2);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 550);
}
self.mem[p as usize].set_b1(LEVEL_ONE);
self.mem[(p + 2) as usize].set_int(w);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 549);
}
self.delete_sa_ref(p);
}

pub fn sa_restore(&mut self) {
let mut p: i32 = Default::default();
loop {
p = self.mem[(self.sa_chain + 1) as usize].lh();
if self.mem[p as usize].b1() == LEVEL_ONE {
if self.mem[p as usize].b0() >= DIMEN_VAL_LIMIT {
self.sa_destroy(self.sa_chain);
}
if self.eqtb[(INT_BASE + TRACING_RESTORES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 552);
}
} else {
if self.mem[p as usize].b0() < DIMEN_VAL_LIMIT {
if self.mem[self.sa_chain as usize].b0() < DIMEN_VAL_LIMIT {
let t1 = (p + 2) as usize;
let t2 = self.mem[(self.sa_chain + 2) as usize].int();
self.mem[t1].set_int(t2);
} else {
self.mem[(p + 2) as usize].set_int(0);
}
} else {
self.sa_destroy(p);
let t4 = (p + 1) as usize;
let t5 = self.mem[(self.sa_chain + 1) as usize].rh();
self.mem[t4].set_rh(t5);
}
let t6 = p as usize;
let t7 = self.mem[self.sa_chain as usize].b1();
self.mem[t6].set_b1(t7);
if self.eqtb[(INT_BASE + TRACING_RESTORES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_sa(p, 553);
}
}
self.delete_sa_ref(p);
p = self.sa_chain;
self.sa_chain = self.mem[p as usize].rh();
if self.mem[p as usize].b0() < DIMEN_VAL_LIMIT {
self.free_node(p, WORD_NODE_SIZE);
} else {
self.free_node(p, POINTER_NODE_SIZE);
}
if self.sa_chain == 0 { break; } }
}

pub fn new_save_level(&mut self, mut c: i32) {
if self.save_ptr > self.max_save_stack {
self.max_save_stack = self.save_ptr;
if self.max_save_stack > (self.size.save_size - 7) {
self.overflow(545, self.size.save_size);
}
}
if self.etex_mode == 1 {
let t1 = (self.save_ptr + 0) as usize;
let t2 = self.line;
self.save_stack[t1].set_int(t2);
self.save_ptr = self.save_ptr + 1;
}
let t3 = self.save_ptr as usize;
self.save_stack[t3].set_b0(LEVEL_BOUNDARY);
let t4 = self.save_ptr as usize;
let t5 = self.cur_group;
self.save_stack[t4].set_b1(t5);
let t6 = self.save_ptr as usize;
let t7 = self.cur_boundary;
self.save_stack[t6].set_rh(t7);
if self.cur_level == MAX_QUARTERWORD {
self.overflow(546, MAX_QUARTERWORD - MIN_QUARTERWORD);
}
self.cur_boundary = self.save_ptr;
self.cur_group = c;
if self.eqtb[(INT_BASE + TRACING_GROUPS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.group_trace(false);
}
self.cur_level = self.cur_level + 1;
self.save_ptr = self.save_ptr + 1;
}

pub fn eq_destroy(&mut self, mut w: Word) {
let mut q: i32 = Default::default();
match w.b0() {
111 | 112 | 113 | 114 => { // call, long_call, outer_call, long_outer_call
self.delete_token_ref(w.rh());
}
117 => { // glue_ref
self.delete_glue_ref(w.rh());
}
118 => { // shape_ref
q = w.rh();
if q != 0 {
self.free_node(q, (self.mem[q as usize].lh() + self.mem[q as usize].lh()) + 1);
}
}
119 => { // box_ref
self.flush_node_list(w.rh());
}
71 | 89 => { // toks_register, register
if (w.rh() < self.size.mem_bot) || (w.rh() > ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1)) {
self.delete_sa_ref(w.rh());
}
}
_ => {
}
}
}

pub fn eq_save(&mut self, mut p: i32, mut l: i32) {
if self.save_ptr > self.max_save_stack {
self.max_save_stack = self.save_ptr;
if self.max_save_stack > (self.size.save_size - 7) {
self.overflow(545, self.size.save_size);
}
}
if l == LEVEL_ZERO {
let t1 = self.save_ptr as usize;
self.save_stack[t1].set_b0(RESTORE_ZERO);
} else {
let t2 = self.save_ptr as usize;
let t3 = self.eqtb[(p - ACTIVE_BASE) as usize];
self.save_stack[t2] = t3;
self.save_ptr = self.save_ptr + 1;
let t4 = self.save_ptr as usize;
self.save_stack[t4].set_b0(RESTORE_OLD_VALUE);
}
let t5 = self.save_ptr as usize;
self.save_stack[t5].set_b1(l);
let t6 = self.save_ptr as usize;
self.save_stack[t6].set_rh(p);
self.save_ptr = self.save_ptr + 1;
}

pub fn eq_define(&mut self, mut p: i32, mut t: i32, mut e: i32) {
'exit_on1: {
if ((self.etex_mode == 1) && (self.eqtb[(p - ACTIVE_BASE) as usize].b0() == t)) && (self.eqtb[(p - ACTIVE_BASE) as usize].rh() == e) {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 547);
}
self.eq_destroy(self.eqtb[(p - ACTIVE_BASE) as usize]);
break 'exit_on1;
}
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 548);
}
if self.eqtb[(p - ACTIVE_BASE) as usize].b1() == self.cur_level {
self.eq_destroy(self.eqtb[(p - ACTIVE_BASE) as usize]);
} else {
if self.cur_level > LEVEL_ONE {
self.eq_save(p, self.eqtb[(p - ACTIVE_BASE) as usize].b1());
}
}
let t2 = (p - ACTIVE_BASE) as usize;
let t3 = self.cur_level;
self.eqtb[t2].set_b1(t3);
self.eqtb[(p - ACTIVE_BASE) as usize].set_b0(t);
self.eqtb[(p - ACTIVE_BASE) as usize].set_rh(e);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 549);
}
}
}

pub fn eq_word_define(&mut self, mut p: i32, mut w: i32) {
'exit_on1: {
if (self.etex_mode == 1) && (self.eqtb[(p - ACTIVE_BASE) as usize].int() == w) {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 547);
}
break 'exit_on1;
}
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 548);
}
if self.xeq_level[(p - INT_BASE) as usize] != self.cur_level {
self.eq_save(p, self.xeq_level[(p - INT_BASE) as usize]);
let t2 = (p - INT_BASE) as usize;
let t3 = self.cur_level;
self.xeq_level[t2] = t3;
}
self.eqtb[(p - ACTIVE_BASE) as usize].set_int(w);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 549);
}
}
}

pub fn geq_define(&mut self, mut p: i32, mut t: i32, mut e: i32) {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 550);
}
self.eq_destroy(self.eqtb[(p - ACTIVE_BASE) as usize]);
self.eqtb[(p - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
self.eqtb[(p - ACTIVE_BASE) as usize].set_b0(t);
self.eqtb[(p - ACTIVE_BASE) as usize].set_rh(e);
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 549);
}
}

pub fn geq_word_define(&mut self, mut p: i32, mut w: i32) {
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 550);
}
self.eqtb[(p - ACTIVE_BASE) as usize].set_int(w);
self.xeq_level[(p - INT_BASE) as usize] = LEVEL_ONE;
if self.eqtb[(INT_BASE + TRACING_ASSIGNS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 549);
}
}

pub fn save_for_after(&mut self, mut t: i32) {
if self.cur_level > LEVEL_ONE {
if self.save_ptr > self.max_save_stack {
self.max_save_stack = self.save_ptr;
if self.max_save_stack > (self.size.save_size - 7) {
self.overflow(545, self.size.save_size);
}
}
let t1 = self.save_ptr as usize;
self.save_stack[t1].set_b0(INSERT_TOKEN);
let t2 = self.save_ptr as usize;
self.save_stack[t2].set_b1(LEVEL_ZERO);
let t3 = self.save_ptr as usize;
self.save_stack[t3].set_rh(t);
self.save_ptr = self.save_ptr + 1;
}
}

pub fn back_input(&mut self) {
let mut p: i32 = Default::default();
while ((self.cur_input.state_field == TOKEN_LIST) && (self.cur_input.loc_field == 0)) && (self.cur_input.index_field != V_TEMPLATE) {
self.end_token_list();
}
p = self.get_avail();
let t1 = p as usize;
let t2 = self.cur_tok;
self.mem[t1].set_lh(t2);
if self.cur_tok < RIGHT_BRACE_LIMIT {
if self.cur_tok < LEFT_BRACE_LIMIT {
self.align_state = self.align_state - 1;
} else {
self.align_state = self.align_state + 1;
}
}
if self.input_ptr > self.max_in_stack {
self.max_in_stack = self.input_ptr;
if self.input_ptr == self.size.stack_size {
self.overflow(602, self.size.stack_size);
}
}
let t3 = self.input_ptr as usize;
let t4 = self.cur_input;
self.input_stack[t3] = t4;
self.input_ptr = self.input_ptr + 1;
self.cur_input.state_field = TOKEN_LIST;
self.cur_input.start_field = p;
self.cur_input.index_field = BACKED_UP;
self.cur_input.loc_field = p;
}

pub fn unsave(&mut self) {
let mut p: i32 = Default::default();
let mut l: i32 = Default::default();
let mut t: i32 = Default::default();
let mut a: bool = Default::default();
a = false;
if self.cur_level > LEVEL_ONE {
self.cur_level = self.cur_level - 1;
'done_on1: {
loop {
self.save_ptr = self.save_ptr - 1;
if self.save_stack[self.save_ptr as usize].b0() == LEVEL_BOUNDARY {
break 'done_on1;
}
p = self.save_stack[self.save_ptr as usize].rh();
if self.save_stack[self.save_ptr as usize].b0() == INSERT_TOKEN {
t = self.cur_tok;
self.cur_tok = p;
if a {
p = self.get_avail();
let t2 = p as usize;
let t3 = self.cur_tok;
self.mem[t2].set_lh(t3);
let t4 = p as usize;
let t5 = self.cur_input.loc_field;
self.mem[t4].set_rh(t5);
self.cur_input.loc_field = p;
self.cur_input.start_field = p;
if self.cur_tok < RIGHT_BRACE_LIMIT {
if self.cur_tok < LEFT_BRACE_LIMIT {
self.align_state = self.align_state - 1;
} else {
self.align_state = self.align_state + 1;
}
}
} else {
self.back_input();
a = self.etex_mode == 1;
}
self.cur_tok = t;
} else {
if self.save_stack[self.save_ptr as usize].b0() == RESTORE_SA {
self.sa_restore();
self.sa_chain = p;
self.sa_level = self.save_stack[self.save_ptr as usize].b1();
} else {
if self.save_stack[self.save_ptr as usize].b0() == RESTORE_OLD_VALUE {
l = self.save_stack[self.save_ptr as usize].b1();
self.save_ptr = self.save_ptr - 1;
} else {
let t6 = self.save_ptr as usize;
let t7 = self.eqtb[(UNDEFINED_CONTROL_SEQUENCE - ACTIVE_BASE) as usize];
self.save_stack[t6] = t7;
}
if p < INT_BASE {
if self.eqtb[(p - ACTIVE_BASE) as usize].b1() == LEVEL_ONE {
self.eq_destroy(self.save_stack[self.save_ptr as usize]);
if self.eqtb[(INT_BASE + TRACING_RESTORES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 552);
}
} else {
self.eq_destroy(self.eqtb[(p - ACTIVE_BASE) as usize]);
let t8 = (p - ACTIVE_BASE) as usize;
let t9 = self.save_stack[self.save_ptr as usize];
self.eqtb[t8] = t9;
if self.eqtb[(INT_BASE + TRACING_RESTORES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 553);
}
}
} else {
if self.xeq_level[(p - INT_BASE) as usize] != LEVEL_ONE {
let t10 = (p - ACTIVE_BASE) as usize;
let t11 = self.save_stack[self.save_ptr as usize];
self.eqtb[t10] = t11;
self.xeq_level[(p - INT_BASE) as usize] = l;
if self.eqtb[(INT_BASE + TRACING_RESTORES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 553);
}
} else {
if self.eqtb[(INT_BASE + TRACING_RESTORES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.restore_trace(p, 552);
}
}
}
}
}
}
}
if self.eqtb[(INT_BASE + TRACING_GROUPS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.group_trace(true);
}
if self.grp_stack[self.in_open as usize] == self.cur_boundary {
self.group_warning();
}
self.cur_group = self.save_stack[self.save_ptr as usize].b1();
self.cur_boundary = self.save_stack[self.save_ptr as usize].rh();
if self.etex_mode == 1 {
self.save_ptr = self.save_ptr - 1;
}
} else {
self.confusion(551);
}
}

pub fn prepare_mag(&mut self) {
if (self.mag_set > 0) && (self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int() != self.mag_set) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(555);
self.print_int(self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int());
self.print(556);
self.print_nl(557);
self.help_ptr = 2;
self.help_line[1] = 558;
self.help_line[0] = 559;
self.int_error(self.mag_set);
self.geq_word_define(INT_BASE + MAG_CODE, self.mag_set);
}
if (self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int() <= 0) || (self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int() > 32768) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(560);
self.help_ptr = 1;
self.help_line[0] = 561;
self.int_error(self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int());
self.geq_word_define(INT_BASE + MAG_CODE, 1000);
}
self.mag_set = self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int();
}

pub fn token_show(&mut self, mut p: i32) {
if p != 0 {
self.show_token_list(self.mem[p as usize].rh(), 0, 10000000);
}
}

pub fn print_meaning(&mut self) {
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
if self.cur_cmd >= CALL {
self.print_char(58);
self.print_ln();
self.token_show(self.cur_chr);
} else {
if (self.cur_cmd == TOP_BOT_MARK) && (self.cur_chr < 5) {
self.print_char(58);
self.print_ln();
self.token_show(self.cur_mark[(self.cur_chr - TOP_MARK_CODE) as usize]);
}
}
}

pub fn show_cur_cmd_chr(&mut self) {
let mut n: i32 = Default::default();
let mut l: i32 = Default::default();
let mut p: i32 = Default::default();
self.begin_diagnostic();
self.print_nl(123);
if self.cur_list.mode_field != self.shown_mode {
self.print_mode(self.cur_list.mode_field);
self.print(575);
self.shown_mode = self.cur_list.mode_field;
}
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
if self.eqtb[(INT_BASE + TRACING_IFS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.cur_cmd >= IF_TEST {
if self.cur_cmd <= FI_OR_ELSE {
self.print(575);
if self.cur_cmd == FI_OR_ELSE {
self.print_cmd_chr(IF_TEST, self.cur_if);
self.print_char(32);
n = 0;
l = self.if_line;
} else {
n = 1;
l = self.line;
}
p = self.cond_ptr;
while p != 0 {
n = n + 1;
p = self.mem[p as usize].rh();
}
self.print(576);
self.print_int(n);
self.print_char(41);
if l != 0 {
self.print(1353);
self.print_int(l);
}
}
}
}
self.print_char(125);
self.end_diagnostic(false);
}

pub fn begin_token_list(&mut self, mut p: i32, mut t: i32) {
if self.input_ptr > self.max_in_stack {
self.max_in_stack = self.input_ptr;
if self.input_ptr == self.size.stack_size {
self.overflow(602, self.size.stack_size);
}
}
let t1 = self.input_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
self.input_ptr = self.input_ptr + 1;
self.cur_input.state_field = TOKEN_LIST;
self.cur_input.start_field = p;
self.cur_input.index_field = t;
if t >= MACRO {
let t3 = p as usize;
let t4 = self.mem[p as usize].lh() + 1;
self.mem[t3].set_lh(t4);
if t == MACRO {
self.cur_input.limit_field = self.param_ptr;
} else {
self.cur_input.loc_field = self.mem[p as usize].rh();
if self.eqtb[(INT_BASE + TRACING_MACROS_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.begin_diagnostic();
self.print_nl(339);
match t {
14 => { // mark_text
self.print_esc(356);
}
20 => { // write_text
self.print_esc(603);
}
_ => {
self.print_cmd_chr(ASSIGN_TOKS, (t - OUTPUT_TEXT) + OUTPUT_ROUTINE_LOC);
}
}
self.print(563);
self.token_show(p);
self.end_diagnostic(false);
}
}
} else {
self.cur_input.loc_field = p;
}
}

pub fn end_token_list(&mut self) {
if self.cur_input.index_field >= BACKED_UP {
if self.cur_input.index_field <= INSERTED {
self.flush_list(self.cur_input.start_field);
} else {
self.delete_token_ref(self.cur_input.start_field);
if self.cur_input.index_field == MACRO {
while self.param_ptr > self.cur_input.limit_field {
self.param_ptr = self.param_ptr - 1;
self.flush_list(self.param_stack[self.param_ptr as usize]);
}
}
}
} else {
if self.cur_input.index_field == U_TEMPLATE {
if self.align_state > 500000 {
self.align_state = 0;
} else {
self.fatal_error(604);
}
}
}
self.input_ptr = self.input_ptr - 1;
self.cur_input = self.input_stack[self.input_ptr as usize];
if self.interrupt != 0 {
self.pause_for_instructions();
}
}

pub fn back_error(&mut self) {
self.ok_to_interrupt = false;
self.back_input();
self.ok_to_interrupt = true;
self.error();
}

pub fn ins_error(&mut self) {
self.ok_to_interrupt = false;
self.back_input();
self.cur_input.index_field = INSERTED;
self.ok_to_interrupt = true;
self.error();
}

pub fn end_file_reading(&mut self) {
self.first = self.cur_input.start_field;
self.line = self.line_stack[(self.cur_input.index_field - 1) as usize];
if (self.cur_input.name_field == 18) || (self.cur_input.name_field == 19) {
self.pseudo_close();
} else {
if self.cur_input.name_field > 17 {
self.a_close(Stream::InputFile(self.cur_input.index_field));
}
}
self.input_ptr = self.input_ptr - 1;
self.cur_input = self.input_stack[self.input_ptr as usize];
self.in_open = self.in_open - 1;
}

pub fn check_outer_validity(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
if self.scanner_status != NORMAL {
self.deletions_allowed = false;
if self.cur_cs != 0 {
if ((self.cur_input.state_field == TOKEN_LIST) || (self.cur_input.name_field < 1)) || (self.cur_input.name_field > 17) {
p = self.get_avail();
let t1 = p as usize;
let t2 = 4095 + self.cur_cs;
self.mem[t1].set_lh(t2);
self.begin_token_list(p, BACKED_UP);
}
self.cur_cmd = SPACER;
self.cur_chr = 32;
}
if self.scanner_status > SKIPPING {
self.runaway();
if self.cur_cs == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(613);
} else {
self.cur_cs = 0;
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(614);
}
self.print(615);
p = self.get_avail();
match self.scanner_status {
2 => { // defining
self.print(578);
self.mem[p as usize].set_lh(RIGHT_BRACE_TOKEN + 125);
}
3 => { // matching
self.print(621);
let t4 = p as usize;
let t5 = self.par_token;
self.mem[t4].set_lh(t5);
self.long_state = OUTER_CALL;
}
4 => { // aligning
self.print(580);
self.mem[p as usize].set_lh(RIGHT_BRACE_TOKEN + 125);
q = p;
p = self.get_avail();
self.mem[p as usize].set_rh(q);
self.mem[p as usize].set_lh(4095 + FROZEN_CR);
self.align_state = -1000000;
}
5 => { // absorbing
self.print(581);
self.mem[p as usize].set_lh(RIGHT_BRACE_TOKEN + 125);
}
_ => {
}
}
self.begin_token_list(p, INSERTED);
self.print(616);
self.sprint_cs(self.warning_index);
self.help_ptr = 4;
self.help_line[3] = 617;
self.help_line[2] = 618;
self.help_line[1] = 619;
self.help_line[0] = 620;
self.error();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(607);
self.print_cmd_chr(IF_TEST, self.cur_if);
self.print(608);
self.print_int(self.skip_line);
self.help_ptr = 3;
self.help_line[2] = 609;
self.help_line[1] = 610;
self.help_line[0] = 611;
if self.cur_cs != 0 {
self.cur_cs = 0;
} else {
self.help_line[2] = 612;
}
self.cur_tok = 4095 + FROZEN_FI;
self.ins_error();
}
self.deletions_allowed = true;
}
}

pub fn firm_up_the_line(&mut self) {
let mut k: i32 = Default::default();
self.cur_input.limit_field = self.last;
if self.eqtb[(INT_BASE + PAUSING_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.interaction > NONSTOP_MODE {
self.print_ln();
if self.cur_input.start_field < self.cur_input.limit_field {
for t1 in self.cur_input.start_field..=self.cur_input.limit_field - 1 { k = t1;
self.print(i32::from(self.buffer[k as usize]));
}
}
self.first = self.cur_input.limit_field;
self.print(627);
self.term_input();
if self.last > self.first {
for t2 in self.first..=self.last - 1 { k = t2;
let t3 = ((k + self.cur_input.start_field) - self.first) as usize;
let t4 = self.buffer[k as usize];
self.buffer[t3] = t4;
}
self.cur_input.limit_field = (self.cur_input.start_field + self.last) - self.first;
}
}
}
}

pub fn get_next(&mut self) {
let mut k: i32 = Default::default();
let mut t: i32 = Default::default();
let mut cat: i32 = Default::default();
let mut c: i32 = Default::default();
let mut cc: i32 = Default::default();
let mut d: i32 = Default::default();
'restart_again1: loop {
self.cur_cs = 0;
'exit_on1: {
if self.cur_input.state_field != TOKEN_LIST {
'switch_again2: loop {
if self.cur_input.loc_field <= self.cur_input.limit_field {
self.cur_chr = i32::from(self.buffer[self.cur_input.loc_field as usize]);
self.cur_input.loc_field = self.cur_input.loc_field + 1;
'reswitch_again3: loop {
self.cur_cmd = self.eqtb[(CAT_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
match self.cur_input.state_field + self.cur_cmd {
10 | 26 | 42 | 27 | 43 => { // mid_line+ignore, skip_blanks+ignore, new_line+ignore, skip_blanks+spacer, new_line+spacer
continue 'switch_again2;
}
1 | 17 | 33 => { // mid_line+escape, skip_blanks+escape, new_line+escape
'found_on4: {
if self.cur_input.loc_field > self.cur_input.limit_field {
self.cur_cs = NULL_CS;
} else {
'start_cs_again5: loop {
k = self.cur_input.loc_field;
self.cur_chr = i32::from(self.buffer[k as usize]);
cat = self.eqtb[(CAT_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
k = k + 1;
if cat == LETTER {
self.cur_input.state_field = SKIP_BLANKS;
} else {
if cat == SPACER {
self.cur_input.state_field = SKIP_BLANKS;
} else {
self.cur_input.state_field = MID_LINE;
}
}
if (cat == LETTER) && (k <= self.cur_input.limit_field) {
loop {
self.cur_chr = i32::from(self.buffer[k as usize]);
cat = self.eqtb[(CAT_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
k = k + 1;
if (cat != LETTER) || (k > self.cur_input.limit_field) { break; } }
if i32::from(self.buffer[k as usize]) == self.cur_chr {
if cat == SUP_MARK {
if k < self.cur_input.limit_field {
c = i32::from(self.buffer[(k + 1) as usize]);
if c < 128 {
d = 2;
if ((c >= 48) && (c <= 57)) || ((c >= 97) && (c <= 102)) {
if (k + 2) <= self.cur_input.limit_field {
cc = i32::from(self.buffer[(k + 2) as usize]);
if ((cc >= 48) && (cc <= 57)) || ((cc >= 97) && (cc <= 102)) {
d = d + 1;
}
}
}
if d > 2 {
if c <= 57 {
self.cur_chr = c - 48;
} else {
self.cur_chr = (c - 97) + 10;
}
if cc <= 57 {
self.cur_chr = ((16 * self.cur_chr) + cc) - 48;
} else {
self.cur_chr = (((16 * self.cur_chr) + cc) - 97) + 10;
}
let t6 = (k - 1) as usize;
let t7 = (self.cur_chr) as u8;
self.buffer[t6] = t7;
} else {
if c < 64 {
let t8 = (k - 1) as usize;
let t9 = (c + 64) as u8;
self.buffer[t8] = t9;
} else {
let t10 = (k - 1) as usize;
let t11 = (c - 64) as u8;
self.buffer[t10] = t11;
}
}
self.cur_input.limit_field = self.cur_input.limit_field - d;
self.first = self.first - d;
while k <= self.cur_input.limit_field {
let t12 = k as usize;
let t13 = self.buffer[(k + d) as usize];
self.buffer[t12] = t13;
k = k + 1;
}
continue 'start_cs_again5;
}
}
}
}
if cat != LETTER {
k = k - 1;
}
if k > (self.cur_input.loc_field + 1) {
self.cur_cs = self.id_lookup(self.cur_input.loc_field, k - self.cur_input.loc_field);
self.cur_input.loc_field = k;
break 'found_on4;
}
} else {
if i32::from(self.buffer[k as usize]) == self.cur_chr {
if cat == SUP_MARK {
if k < self.cur_input.limit_field {
c = i32::from(self.buffer[(k + 1) as usize]);
if c < 128 {
d = 2;
if ((c >= 48) && (c <= 57)) || ((c >= 97) && (c <= 102)) {
if (k + 2) <= self.cur_input.limit_field {
cc = i32::from(self.buffer[(k + 2) as usize]);
if ((cc >= 48) && (cc <= 57)) || ((cc >= 97) && (cc <= 102)) {
d = d + 1;
}
}
}
if d > 2 {
if c <= 57 {
self.cur_chr = c - 48;
} else {
self.cur_chr = (c - 97) + 10;
}
if cc <= 57 {
self.cur_chr = ((16 * self.cur_chr) + cc) - 48;
} else {
self.cur_chr = (((16 * self.cur_chr) + cc) - 97) + 10;
}
let t14 = (k - 1) as usize;
let t15 = (self.cur_chr) as u8;
self.buffer[t14] = t15;
} else {
if c < 64 {
let t16 = (k - 1) as usize;
let t17 = (c + 64) as u8;
self.buffer[t16] = t17;
} else {
let t18 = (k - 1) as usize;
let t19 = (c - 64) as u8;
self.buffer[t18] = t19;
}
}
self.cur_input.limit_field = self.cur_input.limit_field - d;
self.first = self.first - d;
while k <= self.cur_input.limit_field {
let t20 = k as usize;
let t21 = self.buffer[(k + d) as usize];
self.buffer[t20] = t21;
k = k + 1;
}
continue 'start_cs_again5;
}
}
}
}
}
break; }
self.cur_cs = SINGLE_BASE + i32::from(self.buffer[self.cur_input.loc_field as usize]);
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
}
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
if self.cur_cmd >= OUTER_CALL {
self.check_outer_validity();
}
}
14 | 30 | 46 => { // mid_line+active_char, skip_blanks+active_char, new_line+active_char
self.cur_cs = self.cur_chr + ACTIVE_BASE;
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
self.cur_input.state_field = MID_LINE;
if self.cur_cmd >= OUTER_CALL {
self.check_outer_validity();
}
}
8 | 24 | 40 => { // mid_line+sup_mark, skip_blanks+sup_mark, new_line+sup_mark
if self.cur_chr == i32::from(self.buffer[self.cur_input.loc_field as usize]) {
if self.cur_input.loc_field < self.cur_input.limit_field {
c = i32::from(self.buffer[(self.cur_input.loc_field + 1) as usize]);
if c < 128 {
self.cur_input.loc_field = self.cur_input.loc_field + 2;
if ((c >= 48) && (c <= 57)) || ((c >= 97) && (c <= 102)) {
if self.cur_input.loc_field <= self.cur_input.limit_field {
cc = i32::from(self.buffer[self.cur_input.loc_field as usize]);
if ((cc >= 48) && (cc <= 57)) || ((cc >= 97) && (cc <= 102)) {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
if c <= 57 {
self.cur_chr = c - 48;
} else {
self.cur_chr = (c - 97) + 10;
}
if cc <= 57 {
self.cur_chr = ((16 * self.cur_chr) + cc) - 48;
} else {
self.cur_chr = (((16 * self.cur_chr) + cc) - 97) + 10;
}
continue 'reswitch_again3;
}
}
}
if c < 64 {
self.cur_chr = c + 64;
} else {
self.cur_chr = c - 64;
}
continue 'reswitch_again3;
}
}
}
self.cur_input.state_field = MID_LINE;
}
16 | 32 | 48 => { // mid_line+invalid_char, skip_blanks+invalid_char, new_line+invalid_char
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(622);
self.help_ptr = 2;
self.help_line[1] = 623;
self.help_line[0] = 624;
self.deletions_allowed = false;
self.error();
self.deletions_allowed = true;
continue 'restart_again1;
}
11 => { // mid_line+spacer
self.cur_input.state_field = SKIP_BLANKS;
self.cur_chr = 32;
}
6 => { // mid_line+car_ret
self.cur_input.loc_field = self.cur_input.limit_field + 1;
self.cur_cmd = SPACER;
self.cur_chr = 32;
}
22 | 15 | 31 | 47 => { // skip_blanks+car_ret, mid_line+comment, skip_blanks+comment, new_line+comment
self.cur_input.loc_field = self.cur_input.limit_field + 1;
continue 'switch_again2;
}
38 => { // new_line+car_ret
self.cur_input.loc_field = self.cur_input.limit_field + 1;
self.cur_cs = self.par_loc;
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
if self.cur_cmd >= OUTER_CALL {
self.check_outer_validity();
}
}
2 => { // mid_line+left_brace
self.align_state = self.align_state + 1;
}
18 | 34 => { // skip_blanks+left_brace, new_line+left_brace
self.cur_input.state_field = MID_LINE;
self.align_state = self.align_state + 1;
}
3 => { // mid_line+right_brace
self.align_state = self.align_state - 1;
}
19 | 35 => { // skip_blanks+right_brace, new_line+right_brace
self.cur_input.state_field = MID_LINE;
self.align_state = self.align_state - 1;
}
20 | 21 | 23 | 25 | 28 | 29 | 36 | 37 | 39 | 41 | 44 | 45 => { // skip_blanks+math_shift, skip_blanks+tab_mark, skip_blanks+mac_param, skip_blanks+sub_mark, skip_blanks+letter, skip_blanks+other_char, new_line+math_shift, new_line+tab_mark, new_line+mac_param, new_line+sub_mark, new_line+letter, new_line+other_char
self.cur_input.state_field = MID_LINE;
}
_ => {
}
}
break; }
} else {
self.cur_input.state_field = NEW_LINE;
if self.cur_input.name_field > 17 {
self.line = self.line + 1;
self.first = self.cur_input.start_field;
if !self.force_eof {
if self.cur_input.name_field <= 19 {
if self.pseudo_input() {
self.firm_up_the_line();
} else {
if (self.eqtb[(EVERY_EOF_LOC - ACTIVE_BASE) as usize].rh() != 0) && (!self.eof_seen[(self.cur_input.index_field - 1) as usize]) {
self.cur_input.limit_field = self.first - 1;
let t24 = (self.cur_input.index_field - 1) as usize;
self.eof_seen[t24] = true;
self.begin_token_list(self.eqtb[(EVERY_EOF_LOC - ACTIVE_BASE) as usize].rh(), EVERY_EOF_TEXT);
continue 'restart_again1;
} else {
self.force_eof = true;
}
}
} else {
if self.input_ln(Stream::InputFile(self.cur_input.index_field), true) {
self.firm_up_the_line();
} else {
if (self.eqtb[(EVERY_EOF_LOC - ACTIVE_BASE) as usize].rh() != 0) && (!self.eof_seen[(self.cur_input.index_field - 1) as usize]) {
self.cur_input.limit_field = self.first - 1;
let t25 = (self.cur_input.index_field - 1) as usize;
self.eof_seen[t25] = true;
self.begin_token_list(self.eqtb[(EVERY_EOF_LOC - ACTIVE_BASE) as usize].rh(), EVERY_EOF_TEXT);
continue 'restart_again1;
} else {
self.force_eof = true;
}
}
}
}
if self.force_eof {
if self.eqtb[(INT_BASE + TRACING_NESTING_CODE - ACTIVE_BASE) as usize].int() > 0 {
if (self.grp_stack[self.in_open as usize] != self.cur_boundary) || (self.if_stack[self.in_open as usize] != self.cond_ptr) {
self.file_warning();
}
}
if self.cur_input.name_field >= 19 {
self.print_char(41);
self.open_parens = self.open_parens - 1;
self.flush_terminal();
}
self.force_eof = false;
self.end_file_reading();
self.check_outer_validity();
continue 'restart_again1;
}
if (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() < 0) || (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() > 255) {
self.cur_input.limit_field = self.cur_input.limit_field - 1;
} else {
let t26 = self.cur_input.limit_field as usize;
let t27 = (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int()) as u8;
self.buffer[t26] = t27;
}
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
} else {
if !(self.cur_input.name_field == 0) {
self.cur_cmd = 0;
self.cur_chr = 0;
break 'exit_on1;
}
if self.input_ptr > 0 {
self.end_file_reading();
continue 'restart_again1;
}
if self.selector < LOG_ONLY {
self.open_log_file();
}
if self.interaction > NONSTOP_MODE {
if (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() < 0) || (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() > 255) {
self.cur_input.limit_field = self.cur_input.limit_field + 1;
}
if self.cur_input.limit_field == self.cur_input.start_field {
self.print_nl(625);
}
self.print_ln();
self.first = self.cur_input.start_field;
self.print(42);
self.term_input();
self.cur_input.limit_field = self.last;
if (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() < 0) || (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() > 255) {
self.cur_input.limit_field = self.cur_input.limit_field - 1;
} else {
let t28 = self.cur_input.limit_field as usize;
let t29 = (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int()) as u8;
self.buffer[t28] = t29;
}
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
} else {
self.fatal_error(626);
}
}
if self.interrupt != 0 {
self.pause_for_instructions();
}
continue 'switch_again2;
}
break; }
} else {
if self.cur_input.loc_field != 0 {
t = self.mem[self.cur_input.loc_field as usize].lh();
self.cur_input.loc_field = self.mem[self.cur_input.loc_field as usize].rh();
if t >= 4095 {
self.cur_cs = t - 4095;
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
if self.cur_cmd >= OUTER_CALL {
if self.cur_cmd == DONT_EXPAND {
self.cur_cs = self.mem[self.cur_input.loc_field as usize].lh() - 4095;
self.cur_input.loc_field = 0;
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
if self.cur_cmd > MAX_COMMAND {
self.cur_cmd = RELAX;
self.cur_chr = NO_EXPAND_FLAG;
}
} else {
self.check_outer_validity();
}
}
} else {
self.cur_cmd = t / 256;
self.cur_chr = t % 256;
match self.cur_cmd {
1 => { // left_brace
self.align_state = self.align_state + 1;
}
2 => { // right_brace
self.align_state = self.align_state - 1;
}
5 => { // out_param
self.begin_token_list(self.param_stack[((self.cur_input.limit_field + self.cur_chr) - 1) as usize], PARAMETER);
continue 'restart_again1;
}
_ => {
}
}
}
} else {
self.end_token_list();
continue 'restart_again1;
}
}
if self.cur_cmd <= CAR_RET {
if self.cur_cmd >= TAB_MARK {
if self.align_state == 0 {
if (self.scanner_status == ALIGNING) || (self.cur_align == 0) {
self.fatal_error(604);
}
self.cur_cmd = self.mem[(self.cur_align + LIST_OFFSET) as usize].lh();
let t30 = (self.cur_align + LIST_OFFSET) as usize;
let t31 = self.cur_chr;
self.mem[t30].set_lh(t31);
if self.cur_cmd == OMIT {
self.begin_token_list(self.size.mem_top - 10, V_TEMPLATE);
} else {
self.begin_token_list(self.mem[(self.cur_align + DEPTH_OFFSET) as usize].int(), V_TEMPLATE);
}
self.align_state = 1000000;
continue 'restart_again1;
}
}
}
}
break; }
}

pub fn macro_call(&mut self) {
let mut r: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
let mut rbrace_ptr: i32 = Default::default();
let mut n: i32 = Default::default();
let mut unbalance: i32 = Default::default();
let mut m: i32 = Default::default();
let mut ref_count: i32 = Default::default();
let mut save_scanner_status: i32 = Default::default();
let mut save_warning_index: i32 = Default::default();
let mut match_chr: i32 = Default::default();
save_scanner_status = self.scanner_status;
save_warning_index = self.warning_index;
self.warning_index = self.cur_cs;
ref_count = self.cur_chr;
r = self.mem[ref_count as usize].rh();
n = 0;
if self.eqtb[(INT_BASE + TRACING_MACROS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
self.print_ln();
self.print_cs(self.warning_index);
self.token_show(ref_count);
self.end_diagnostic(false);
}
if self.mem[r as usize].lh() == PROTECTED_TOKEN {
r = self.mem[r as usize].rh();
}
'exit_on1: {
if self.mem[r as usize].lh() != END_MATCH_TOKEN {
self.scanner_status = MATCHING;
unbalance = 0;
self.long_state = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
if self.long_state >= OUTER_CALL {
self.long_state = self.long_state - 2;
}
loop {
self.mem[(self.size.mem_top - 3) as usize].set_rh(0);
if (self.mem[r as usize].lh() > (MATCH_TOKEN + 255)) || (self.mem[r as usize].lh() < MATCH_TOKEN) {
s = 0;
} else {
match_chr = self.mem[r as usize].lh() - MATCH_TOKEN;
s = self.mem[r as usize].rh();
r = s;
p = self.size.mem_top - 3;
m = 0;
}
'continue_again2: loop {
self.get_token();
'found_on2: {
if self.cur_tok == self.mem[r as usize].lh() {
r = self.mem[r as usize].rh();
if (self.mem[r as usize].lh() >= MATCH_TOKEN) && (self.mem[r as usize].lh() <= END_MATCH_TOKEN) {
if self.cur_tok < LEFT_BRACE_LIMIT {
self.align_state = self.align_state - 1;
}
break 'found_on2;
} else {
continue 'continue_again2;
}
}
if s != r {
if s == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(659);
self.sprint_cs(self.warning_index);
self.print(660);
self.help_ptr = 4;
self.help_line[3] = 661;
self.help_line[2] = 662;
self.help_line[1] = 663;
self.help_line[0] = 664;
self.error();
break 'exit_on1;
} else {
t = s;
loop {
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t10 = q as usize;
let t11 = self.mem[t as usize].lh();
self.mem[t10].set_lh(t11);
p = q;
m = m + 1;
u = self.mem[t as usize].rh();
v = s;
'done_on8: {
loop {
if u == r {
if self.cur_tok != self.mem[v as usize].lh() {
break 'done_on8;
} else {
r = self.mem[v as usize].rh();
continue 'continue_again2;
}
}
if self.mem[u as usize].lh() != self.mem[v as usize].lh() {
break 'done_on8;
}
u = self.mem[u as usize].rh();
v = self.mem[v as usize].rh();
}
}
t = self.mem[t as usize].rh();
if t == r { break; } }
r = s;
}
}
if self.cur_tok == self.par_token {
if self.long_state != LONG_CALL {
if self.long_state == CALL {
self.runaway();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(654);
self.sprint_cs(self.warning_index);
self.print(655);
self.help_ptr = 3;
self.help_line[2] = 656;
self.help_line[1] = 657;
self.help_line[0] = 658;
self.back_error();
}
let t15 = n as usize;
let t16 = self.mem[(self.size.mem_top - 3) as usize].rh();
self.pstack[t15] = t16;
self.align_state = self.align_state - unbalance;
for t17 in 0..=n { m = t17;
self.flush_list(self.pstack[m as usize]);
}
break 'exit_on1;
}
}
if self.cur_tok < RIGHT_BRACE_LIMIT {
if self.cur_tok < LEFT_BRACE_LIMIT {
unbalance = 1;
'done1_on18: {
loop {
q = self.avail;
if q == 0 {
q = self.get_avail();
} else {
self.avail = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(0);
self.dyn_used = self.dyn_used + 1;
}
self.mem[p as usize].set_rh(q);
let t21 = q as usize;
let t22 = self.cur_tok;
self.mem[t21].set_lh(t22);
p = q;
self.get_token();
if self.cur_tok == self.par_token {
if self.long_state != LONG_CALL {
if self.long_state == CALL {
self.runaway();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(654);
self.sprint_cs(self.warning_index);
self.print(655);
self.help_ptr = 3;
self.help_line[2] = 656;
self.help_line[1] = 657;
self.help_line[0] = 658;
self.back_error();
}
let t26 = n as usize;
let t27 = self.mem[(self.size.mem_top - 3) as usize].rh();
self.pstack[t26] = t27;
self.align_state = self.align_state - unbalance;
for t28 in 0..=n { m = t28;
self.flush_list(self.pstack[m as usize]);
}
break 'exit_on1;
}
}
if self.cur_tok < RIGHT_BRACE_LIMIT {
if self.cur_tok < LEFT_BRACE_LIMIT {
unbalance = unbalance + 1;
} else {
unbalance = unbalance - 1;
if unbalance == 0 {
break 'done1_on18;
}
}
}
}
}
rbrace_ptr = p;
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t30 = q as usize;
let t31 = self.cur_tok;
self.mem[t30].set_lh(t31);
p = q;
} else {
self.back_input();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(646);
self.sprint_cs(self.warning_index);
self.print(647);
self.help_ptr = 6;
self.help_line[5] = 648;
self.help_line[4] = 649;
self.help_line[3] = 650;
self.help_line[2] = 651;
self.help_line[1] = 652;
self.help_line[0] = 653;
self.align_state = self.align_state + 1;
self.long_state = CALL;
self.cur_tok = self.par_token;
self.ins_error();
continue 'continue_again2;
}
} else {
if self.cur_tok == SPACE_TOKEN {
if self.mem[r as usize].lh() <= END_MATCH_TOKEN {
if self.mem[r as usize].lh() >= MATCH_TOKEN {
continue 'continue_again2;
}
}
}
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t39 = q as usize;
let t40 = self.cur_tok;
self.mem[t39].set_lh(t40);
p = q;
}
m = m + 1;
if self.mem[r as usize].lh() > END_MATCH_TOKEN {
continue 'continue_again2;
}
if self.mem[r as usize].lh() < MATCH_TOKEN {
continue 'continue_again2;
}
}
break; }
if s != 0 {
if (m == 1) && (self.mem[p as usize].lh() < RIGHT_BRACE_LIMIT) {
self.mem[rbrace_ptr as usize].set_rh(0);
let t42 = p as usize;
let t43 = self.avail;
self.mem[t42].set_rh(t43);
self.avail = p;
self.dyn_used = self.dyn_used - 1;
p = self.mem[(self.size.mem_top - 3) as usize].rh();
let t44 = n as usize;
let t45 = self.mem[p as usize].rh();
self.pstack[t44] = t45;
let t46 = p as usize;
let t47 = self.avail;
self.mem[t46].set_rh(t47);
self.avail = p;
self.dyn_used = self.dyn_used - 1;
} else {
let t48 = n as usize;
let t49 = self.mem[(self.size.mem_top - 3) as usize].rh();
self.pstack[t48] = t49;
}
n = n + 1;
if self.eqtb[(INT_BASE + TRACING_MACROS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
self.print_nl(match_chr);
self.print_int(n);
self.print(665);
self.show_token_list(self.pstack[(n - 1) as usize], 0, 1000);
self.end_diagnostic(false);
}
}
if self.mem[r as usize].lh() == END_MATCH_TOKEN { break; } }
}
while ((self.cur_input.state_field == TOKEN_LIST) && (self.cur_input.loc_field == 0)) && (self.cur_input.index_field != V_TEMPLATE) {
self.end_token_list();
}
self.begin_token_list(ref_count, MACRO);
self.cur_input.name_field = self.warning_index;
self.cur_input.loc_field = self.mem[r as usize].rh();
if n > 0 {
if (self.param_ptr + n) > self.max_param_stack {
self.max_param_stack = self.param_ptr + n;
if self.max_param_stack > self.size.param_size {
self.overflow(645, self.size.param_size);
}
}
for t50 in 0..=n - 1 { m = t50;
let t51 = (self.param_ptr + m) as usize;
let t52 = self.pstack[m as usize];
self.param_stack[t51] = t52;
}
self.param_ptr = self.param_ptr + n;
}
}
self.scanner_status = save_scanner_status;
self.warning_index = save_warning_index;
}

pub fn insert_relax(&mut self) {
self.cur_tok = 4095 + self.cur_cs;
self.back_input();
self.cur_tok = 4095 + FROZEN_RELAX;
self.back_input();
self.cur_input.index_field = INSERTED;
}

pub fn pseudo_start(&mut self) {
let mut old_setting: i32 = Default::default();
let mut s: i32 = Default::default();
let mut l: i32 = Default::default();
let mut m: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut w: Word = Default::default();
let mut nl: i32 = Default::default();
let mut sz: i32 = Default::default();
self.scan_general_text();
old_setting = self.selector;
self.selector = NEW_STRING;
self.token_show(self.size.mem_top - 3);
self.selector = old_setting;
self.flush_list(self.mem[(self.size.mem_top - 3) as usize].rh());
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
s = self.make_string();
let t1 = self.pool_ptr as usize;
let t2 = (32) as u8;
self.str_pool[t1] = t2;
l = self.str_start[s as usize];
nl = self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int();
p = self.get_avail();
q = p;
while l < self.pool_ptr {
m = l;
while (l < self.pool_ptr) && (i32::from(self.str_pool[l as usize]) != nl) {
l = l + 1;
}
sz = ((l - m) + 7) / 4;
if sz == 1 {
sz = 2;
}
r = self.get_node(sz);
self.mem[q as usize].set_rh(r);
q = r;
self.mem[q as usize].set_lh(sz + 0);
while sz > 2 {
sz = sz - 1;
r = r + 1;
w.set_b0(i32::from(self.str_pool[m as usize]) + MIN_QUARTERWORD);
w.set_b1(i32::from(self.str_pool[(m + 1) as usize]) + MIN_QUARTERWORD);
w.set_b2(i32::from(self.str_pool[(m + 2) as usize]) + MIN_QUARTERWORD);
w.set_b3(i32::from(self.str_pool[(m + 3) as usize]) + MIN_QUARTERWORD);
self.mem[r as usize] = w;
m = m + 4;
}
w.set_b0(32 + MIN_QUARTERWORD);
w.set_b1(32 + MIN_QUARTERWORD);
w.set_b2(32 + MIN_QUARTERWORD);
w.set_b3(32 + MIN_QUARTERWORD);
if l > m {
w.set_b0(i32::from(self.str_pool[m as usize]) + MIN_QUARTERWORD);
if l > (m + 1) {
w.set_b1(i32::from(self.str_pool[(m + 1) as usize]) + MIN_QUARTERWORD);
if l > (m + 2) {
w.set_b2(i32::from(self.str_pool[(m + 2) as usize]) + MIN_QUARTERWORD);
if l > (m + 3) {
w.set_b3(i32::from(self.str_pool[(m + 3) as usize]) + MIN_QUARTERWORD);
}
}
}
}
self.mem[(r + 1) as usize] = w;
if i32::from(self.str_pool[l as usize]) == nl {
l = l + 1;
}
}
let t7 = p as usize;
let t8 = self.mem[p as usize].rh();
self.mem[t7].set_lh(t8);
let t9 = p as usize;
let t10 = self.pseudo_files;
self.mem[t9].set_rh(t10);
self.pseudo_files = p;
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
self.begin_file_reading();
self.line = 0;
self.cur_input.limit_field = self.cur_input.start_field;
self.cur_input.loc_field = self.cur_input.limit_field + 1;
if self.eqtb[(INT_BASE + TRACING_SCAN_TOKENS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.term_offset > (self.size.max_print_line - 3) {
self.print_ln();
} else {
if (self.term_offset > 0) || (self.file_offset > 0) {
self.print_char(32);
}
}
self.cur_input.name_field = 19;
self.print(1374);
self.open_parens = self.open_parens + 1;
self.flush_terminal();
} else {
self.cur_input.name_field = 18;
}
}

pub fn scan_register_num(&mut self) {
self.scan_int();
if (self.cur_val < 0) || (self.cur_val > self.max_reg_num) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(696);
self.help_ptr = 2;
let t1 = 1;
let t2 = self.max_reg_help_line;
self.help_line[t1] = t2;
self.help_line[0] = 698;
self.int_error(self.cur_val);
self.cur_val = 0;
}
}

pub fn new_index(&mut self, mut i: i32, mut q: i32) {
let mut k: i32 = Default::default();
self.cur_ptr = self.get_node(INDEX_NODE_SIZE);
let t1 = self.cur_ptr as usize;
self.mem[t1].set_b0(i);
let t2 = self.cur_ptr as usize;
self.mem[t2].set_b1(0);
let t3 = self.cur_ptr as usize;
self.mem[t3].set_rh(q);
for t4 in 1..=INDEX_NODE_SIZE - 1 { k = t4;
let t5 = (self.cur_ptr + k) as usize;
let t6 = self.sa_null;
self.mem[t5] = t6;
}
}

pub fn find_sa_element(&mut self, mut t: i32, mut n: i32, mut w: bool) {
let mut q: i32 = Default::default();
let mut i: i32 = Default::default();
self.cur_ptr = self.sa_root[(t - INT_VAL) as usize];
'exit_on1: {
'not_found4_on1: {
'not_found3_on1: {
'not_found2_on1: {
'not_found1_on1: {
'not_found_on1: {
if self.cur_ptr == 0 {
if w {
break 'not_found_on1;
} else {
break 'exit_on1;
}
}
q = self.cur_ptr;
i = n / 4096;
if (i & 1 != 0) {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].lh();
}
if self.cur_ptr == 0 {
if w {
break 'not_found1_on1;
} else {
break 'exit_on1;
}
}
q = self.cur_ptr;
i = (n / 256) % 16;
if (i & 1 != 0) {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].lh();
}
if self.cur_ptr == 0 {
if w {
break 'not_found2_on1;
} else {
break 'exit_on1;
}
}
q = self.cur_ptr;
i = (n / 16) % 16;
if (i & 1 != 0) {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].lh();
}
if self.cur_ptr == 0 {
if w {
break 'not_found3_on1;
} else {
break 'exit_on1;
}
}
q = self.cur_ptr;
i = n % 16;
if (i & 1 != 0) {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].lh();
}
if (self.cur_ptr == 0) && w {
break 'not_found4_on1;
}
break 'exit_on1;
}
self.new_index(t, 0);
let t2 = (t - INT_VAL) as usize;
let t3 = self.cur_ptr;
self.sa_root[t2] = t3;
q = self.cur_ptr;
i = n / 4096;
}
self.new_index(i, q);
if (i & 1 != 0) {
let t4 = ((q + (i / 2)) + 1) as usize;
let t5 = self.cur_ptr;
self.mem[t4].set_rh(t5);
} else {
let t6 = ((q + (i / 2)) + 1) as usize;
let t7 = self.cur_ptr;
self.mem[t6].set_lh(t7);
}
let t8 = q as usize;
let t9 = self.mem[q as usize].b1() + 1;
self.mem[t8].set_b1(t9);
q = self.cur_ptr;
i = (n / 256) % 16;
}
self.new_index(i, q);
if (i & 1 != 0) {
let t10 = ((q + (i / 2)) + 1) as usize;
let t11 = self.cur_ptr;
self.mem[t10].set_rh(t11);
} else {
let t12 = ((q + (i / 2)) + 1) as usize;
let t13 = self.cur_ptr;
self.mem[t12].set_lh(t13);
}
let t14 = q as usize;
let t15 = self.mem[q as usize].b1() + 1;
self.mem[t14].set_b1(t15);
q = self.cur_ptr;
i = (n / 16) % 16;
}
self.new_index(i, q);
if (i & 1 != 0) {
let t16 = ((q + (i / 2)) + 1) as usize;
let t17 = self.cur_ptr;
self.mem[t16].set_rh(t17);
} else {
let t18 = ((q + (i / 2)) + 1) as usize;
let t19 = self.cur_ptr;
self.mem[t18].set_lh(t19);
}
let t20 = q as usize;
let t21 = self.mem[q as usize].b1() + 1;
self.mem[t20].set_b1(t21);
q = self.cur_ptr;
i = n % 16;
}
if t == MARK_VAL {
self.cur_ptr = self.get_node(MARK_CLASS_NODE_SIZE);
let t22 = (self.cur_ptr + 1) as usize;
let t23 = self.sa_null;
self.mem[t22] = t23;
let t24 = (self.cur_ptr + 2) as usize;
let t25 = self.sa_null;
self.mem[t24] = t25;
let t26 = (self.cur_ptr + 3) as usize;
let t27 = self.sa_null;
self.mem[t26] = t27;
} else {
if t <= DIMEN_VAL {
self.cur_ptr = self.get_node(WORD_NODE_SIZE);
let t28 = (self.cur_ptr + 2) as usize;
self.mem[t28].set_int(0);
let t29 = (self.cur_ptr + 1) as usize;
self.mem[t29].set_rh(n);
} else {
self.cur_ptr = self.get_node(POINTER_NODE_SIZE);
if t <= MU_VAL {
let t30 = (self.cur_ptr + 1) as usize;
let t31 = self.size.mem_bot;
self.mem[t30].set_rh(t31);
let t32 = self.size.mem_bot as usize;
let t33 = self.mem[self.size.mem_bot as usize].rh() + 1;
self.mem[t32].set_rh(t33);
} else {
let t34 = (self.cur_ptr + 1) as usize;
self.mem[t34].set_rh(0);
}
}
let t35 = (self.cur_ptr + 1) as usize;
self.mem[t35].set_lh(0);
}
let t36 = self.cur_ptr as usize;
let t37 = (16 * t) + i;
self.mem[t36].set_b0(t37);
let t38 = self.cur_ptr as usize;
self.mem[t38].set_b1(LEVEL_ONE);
let t39 = self.cur_ptr as usize;
self.mem[t39].set_rh(q);
if (i & 1 != 0) {
let t40 = ((q + (i / 2)) + 1) as usize;
let t41 = self.cur_ptr;
self.mem[t40].set_rh(t41);
} else {
let t42 = ((q + (i / 2)) + 1) as usize;
let t43 = self.cur_ptr;
self.mem[t42].set_lh(t43);
}
let t44 = q as usize;
let t45 = self.mem[q as usize].b1() + 1;
self.mem[t44].set_b1(t45);
}
}

pub fn pass_text(&mut self) {
let mut l: i32 = Default::default();
let mut save_scanner_status: i32 = Default::default();
save_scanner_status = self.scanner_status;
self.scanner_status = SKIPPING;
l = 0;
self.skip_line = self.line;
'done_on1: {
loop {
self.get_next();
if self.cur_cmd == FI_OR_ELSE {
if l == 0 {
break 'done_on1;
}
if self.cur_chr == FI_CODE {
l = l - 1;
}
} else {
if self.cur_cmd == IF_TEST {
l = l + 1;
}
}
}
}
self.scanner_status = save_scanner_status;
if self.eqtb[(INT_BASE + TRACING_IFS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_cur_cmd_chr();
}
}

pub fn start_input(&mut self) {
self.scan_file_name();
if self.cur_ext == 339 {
self.cur_ext = 802;
}
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
'done_on1: {
loop {
self.begin_file_reading();
if self.a_open_in(Stream::InputFile(self.cur_input.index_field)) {
break 'done_on1;
}
if self.cur_area == 339 {
self.pack_file_name(self.cur_name, 795, self.cur_ext);
if self.a_open_in(Stream::InputFile(self.cur_input.index_field)) {
break 'done_on1;
}
}
self.end_file_reading();
self.prompt_file_name(798, 802);
}
}
let t2 = self.a_make_name_string(Stream::InputFile(self.cur_input.index_field));
self.cur_input.name_field = t2;
if self.job_name == 0 {
self.job_name = self.cur_name;
self.open_log_file();
}
if (self.term_offset + (self.str_start[(self.cur_input.name_field + 1) as usize] - self.str_start[self.cur_input.name_field as usize])) > (self.size.max_print_line - 2) {
self.print_ln();
} else {
if (self.term_offset > 0) || (self.file_offset > 0) {
self.print_char(32);
}
}
self.print_char(40);
self.open_parens = self.open_parens + 1;
self.slow_print(self.cur_input.name_field);
self.flush_terminal();
self.cur_input.state_field = NEW_LINE;
if self.cur_input.name_field == (self.str_ptr - 1) {
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
self.cur_input.name_field = self.cur_name;
}
self.line = 1;
if self.input_ln(Stream::InputFile(self.cur_input.index_field), false) {
}
self.firm_up_the_line();
if (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() < 0) || (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() > 255) {
self.cur_input.limit_field = self.cur_input.limit_field - 1;
} else {
let t3 = self.cur_input.limit_field as usize;
let t4 = (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int()) as u8;
self.buffer[t3] = t4;
}
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
}

pub fn conditional(&mut self) {
let mut b: bool = Default::default();
let mut r: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut save_scanner_status: i32 = Default::default();
let mut save_cond_ptr: i32 = Default::default();
let mut this_if: i32 = Default::default();
let mut is_unless: bool = Default::default();
if self.eqtb[(INT_BASE + TRACING_IFS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() <= 1 {
self.show_cur_cmd_chr();
}
}
p = self.get_node(IF_NODE_SIZE);
let t2 = p as usize;
let t3 = self.cond_ptr;
self.mem[t2].set_rh(t3);
let t4 = p as usize;
let t5 = self.if_limit;
self.mem[t4].set_b0(t5);
let t6 = p as usize;
let t7 = self.cur_if;
self.mem[t6].set_b1(t7);
let t8 = (p + 1) as usize;
let t9 = self.if_line;
self.mem[t8].set_int(t9);
self.cond_ptr = p;
self.cur_if = self.cur_chr;
self.if_limit = IF_CODE;
self.if_line = self.line;
save_cond_ptr = self.cond_ptr;
is_unless = self.cur_chr >= UNLESS_CODE;
this_if = self.cur_chr % UNLESS_CODE;
'exit_on1: {
'common_ending_on1: {
match this_if {
0 | 1 => { // if_char_code, if_cat_code
self.get_x_token();
if self.cur_cmd == RELAX {
if self.cur_chr == NO_EXPAND_FLAG {
self.cur_cmd = ACTIVE_CHAR;
self.cur_chr = (self.cur_tok - 4095) - ACTIVE_BASE;
}
}
if (self.cur_cmd > ACTIVE_CHAR) || (self.cur_chr > 255) {
m = RELAX;
n = 256;
} else {
m = self.cur_cmd;
n = self.cur_chr;
}
self.get_x_token();
if self.cur_cmd == RELAX {
if self.cur_chr == NO_EXPAND_FLAG {
self.cur_cmd = ACTIVE_CHAR;
self.cur_chr = (self.cur_tok - 4095) - ACTIVE_BASE;
}
}
if (self.cur_cmd > ACTIVE_CHAR) || (self.cur_chr > 255) {
self.cur_cmd = RELAX;
self.cur_chr = 256;
}
if this_if == IF_CHAR_CODE {
b = n == self.cur_chr;
} else {
b = m == self.cur_cmd;
}
}
2 | 3 => { // if_int_code, if_dim_code
if this_if == IF_INT_CODE {
self.scan_int();
} else {
self.scan_dimen(false, false, false);
}
n = self.cur_val;
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if (self.cur_tok >= (OTHER_TOKEN + 60)) && (self.cur_tok <= (OTHER_TOKEN + 62)) {
r = self.cur_tok - OTHER_TOKEN;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(792);
self.print_cmd_chr(IF_TEST, this_if);
self.help_ptr = 1;
self.help_line[0] = 793;
self.back_error();
r = 61;
}
if this_if == IF_INT_CODE {
self.scan_int();
} else {
self.scan_dimen(false, false, false);
}
match r {
60 => { // 60
b = n < self.cur_val;
}
61 => { // 61
b = n == self.cur_val;
}
62 => { // 62
b = n > self.cur_val;
}
_ => {
}
}
}
4 => { // if_odd_code
self.scan_int();
b = (self.cur_val & 1 != 0);
}
5 => { // if_vmode_code
b = self.cur_list.mode_field.abs() == VMODE;
}
6 => { // if_hmode_code
b = self.cur_list.mode_field.abs() == HMODE;
}
7 => { // if_mmode_code
b = self.cur_list.mode_field.abs() == MMODE;
}
8 => { // if_inner_code
b = self.cur_list.mode_field < 0;
}
9 | 10 | 11 => { // if_void_code, if_hbox_code, if_vbox_code
self.scan_register_num();
if self.cur_val < 256 {
p = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
p = 0;
} else {
p = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
if this_if == IF_VOID_CODE {
b = p == 0;
} else {
if p == 0 {
b = false;
} else {
if this_if == IF_HBOX_CODE {
b = self.mem[p as usize].b0() == HLIST_NODE;
} else {
b = self.mem[p as usize].b0() == VLIST_NODE;
}
}
}
}
12 => { // ifx_code
save_scanner_status = self.scanner_status;
self.scanner_status = NORMAL;
self.get_next();
n = self.cur_cs;
p = self.cur_cmd;
q = self.cur_chr;
self.get_next();
if self.cur_cmd != p {
b = false;
} else {
if self.cur_cmd < CALL {
b = self.cur_chr == q;
} else {
p = self.mem[self.cur_chr as usize].rh();
q = self.mem[self.eqtb[(n - ACTIVE_BASE) as usize].rh() as usize].rh();
if p == q {
b = true;
} else {
while (p != 0) && (q != 0) {
if self.mem[p as usize].lh() != self.mem[q as usize].lh() {
p = 0;
} else {
p = self.mem[p as usize].rh();
q = self.mem[q as usize].rh();
}
}
b = (p == 0) && (q == 0);
}
}
}
self.scanner_status = save_scanner_status;
}
13 => { // if_eof_code
self.scan_four_bit_int();
b = self.read_open[self.cur_val as usize] == CLOSED;
}
14 => { // if_true_code
b = true;
}
15 => { // if_false_code
b = false;
}
17 => { // if_def_code
save_scanner_status = self.scanner_status;
self.scanner_status = NORMAL;
self.get_next();
b = self.cur_cmd != UNDEFINED_CS;
self.scanner_status = save_scanner_status;
}
18 => { // if_cs_code
n = self.get_avail();
p = n;
self.in_csname = self.in_csname + 1;
loop {
self.get_x_token();
if self.cur_cs == 0 {
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t12 = q as usize;
let t13 = self.cur_tok;
self.mem[t12].set_lh(t13);
p = q;
}
if self.cur_cs != 0 { break; } }
self.in_csname = self.in_csname - 1;
if self.cur_cmd != END_CS_NAME {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(634);
self.print_esc(508);
self.print(635);
self.help_ptr = 2;
self.help_line[1] = 636;
self.help_line[0] = 637;
self.back_error();
}
m = self.first;
p = self.mem[n as usize].rh();
while p != 0 {
if m >= self.max_buf_stack {
self.max_buf_stack = m + 1;
if self.max_buf_stack == self.size.buf_size {
self.overflow(257, self.size.buf_size);
}
}
let t16 = m as usize;
let t17 = (self.mem[p as usize].lh() % 256) as u8;
self.buffer[t16] = t17;
m = m + 1;
p = self.mem[p as usize].rh();
}
if m > (self.first + 1) {
self.cur_cs = self.id_lookup(self.first, m - self.first);
} else {
if m == self.first {
self.cur_cs = NULL_CS;
} else {
self.cur_cs = SINGLE_BASE + i32::from(self.buffer[self.first as usize]);
}
}
self.flush_list(n);
b = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0() != UNDEFINED_CS;
}
19 => { // if_font_char_code
self.scan_font_ident();
n = self.cur_val;
self.scan_char_num();
if (i32::from(self.font_bc[(n - FONT_BASE) as usize]) <= self.cur_val) && (i32::from(self.font_ec[(n - FONT_BASE) as usize]) >= self.cur_val) {
b = self.font_info[((self.char_base[(n - FONT_BASE) as usize] + self.cur_val) + MIN_QUARTERWORD) as usize].b0() > MIN_QUARTERWORD;
} else {
b = false;
}
}
21 | 22 | 23 | 24 => { // 21, 22, 23, 24
b = self.ltx_if(this_if);
}
16 => { // if_case_code
self.scan_int();
n = self.cur_val;
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.begin_diagnostic();
self.print(794);
self.print_int(n);
self.print_char(125);
self.end_diagnostic(false);
}
while n != 0 {
self.pass_text();
if self.cond_ptr == save_cond_ptr {
if self.cur_chr == OR_CODE {
n = n - 1;
} else {
break 'common_ending_on1;
}
} else {
if self.cur_chr == FI_CODE {
if self.if_stack[self.in_open as usize] == self.cond_ptr {
self.if_warning();
}
p = self.cond_ptr;
self.if_line = self.mem[(p + 1) as usize].int();
self.cur_if = self.mem[p as usize].b1();
self.if_limit = self.mem[p as usize].b0();
self.cond_ptr = self.mem[p as usize].rh();
self.free_node(p, IF_NODE_SIZE);
}
}
}
self.change_if_limit(OR_CODE, save_cond_ptr);
break 'exit_on1;
}
_ => {
}
}
if is_unless {
b = !b;
}
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.begin_diagnostic();
if b {
self.print(790);
} else {
self.print(791);
}
self.end_diagnostic(false);
}
if b {
self.change_if_limit(ELSE_CODE, save_cond_ptr);
break 'exit_on1;
}
loop {
self.pass_text();
if self.cond_ptr == save_cond_ptr {
if self.cur_chr != OR_CODE {
break 'common_ending_on1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(788);
self.print_esc(786);
self.help_ptr = 1;
self.help_line[0] = 789;
self.error();
} else {
if self.cur_chr == FI_CODE {
if self.if_stack[self.in_open as usize] == self.cond_ptr {
self.if_warning();
}
p = self.cond_ptr;
self.if_line = self.mem[(p + 1) as usize].int();
self.cur_if = self.mem[p as usize].b1();
self.if_limit = self.mem[p as usize].b0();
self.cond_ptr = self.mem[p as usize].rh();
self.free_node(p, IF_NODE_SIZE);
}
}
}
}
if self.cur_chr == FI_CODE {
if self.if_stack[self.in_open as usize] == self.cond_ptr {
self.if_warning();
}
p = self.cond_ptr;
self.if_line = self.mem[(p + 1) as usize].int();
self.cur_if = self.mem[p as usize].b1();
self.if_limit = self.mem[p as usize].b0();
self.cond_ptr = self.mem[p as usize].rh();
self.free_node(p, IF_NODE_SIZE);
} else {
self.if_limit = FI_CODE;
}
}
}

pub fn get_x_token(&mut self) {
let mut r: bool = Default::default();
r = self.at_rest;
'restart_again1: loop {
self.get_next();
'done_on1: {
if self.cur_cmd <= MAX_COMMAND {
break 'done_on1;
}
self.at_rest = false;
if self.cur_cmd >= CALL {
if self.cur_cmd < END_TEMPLATE {
self.macro_call();
} else {
self.cur_cs = FROZEN_ENDV;
self.cur_cmd = ENDV;
break 'done_on1;
}
} else {
self.expand();
}
self.at_rest = r;
continue 'restart_again1;
}
break; }
if self.cur_cs == 0 {
self.cur_tok = (self.cur_cmd * 256) + self.cur_chr;
} else {
self.cur_tok = 4095 + self.cur_cs;
}
}

pub fn conv_toks(&mut self) {
let mut old_setting: i32 = Default::default();
let mut c: i32 = Default::default();
let mut save_scanner_status: i32 = Default::default();
let mut b: i32 = Default::default();
c = self.cur_chr;
'exit_on1: {
if c >= LTX_BASE {
self.ltx_convert(c);
break 'exit_on1;
}
match c {
0 | 1 => { // number_code, roman_numeral_code
self.scan_int();
}
2 | 3 => { // string_code, meaning_code
save_scanner_status = self.scanner_status;
self.scanner_status = NORMAL;
self.get_token();
self.scanner_status = save_scanner_status;
}
4 => { // font_name_code
self.scan_font_ident();
}
5 => { // etex_revision_code
}
6 => { // job_name_code
if self.job_name == 0 {
self.open_log_file();
}
}
_ => {
}
}
old_setting = self.selector;
self.selector = NEW_STRING;
b = self.pool_ptr;
match c {
0 => { // number_code
self.print_int(self.cur_val);
}
1 => { // roman_numeral_code
self.print_roman_int(self.cur_val);
}
2 => { // string_code
if self.cur_cs != 0 {
self.sprint_cs(self.cur_cs);
} else {
self.print_char(self.cur_chr);
}
}
3 => { // meaning_code
self.print_meaning();
}
4 => { // font_name_code
self.print(self.font_name[(self.cur_val - FONT_BASE) as usize]);
if self.font_size[(self.cur_val - FONT_BASE) as usize] != self.font_dsize[(self.cur_val - FONT_BASE) as usize] {
self.print(751);
self.print_scaled(self.font_size[(self.cur_val - FONT_BASE) as usize]);
self.print(402);
}
}
5 => { // etex_revision_code
self.print(256);
}
6 => { // job_name_code
self.print(self.job_name);
}
_ => {
}
}
self.selector = old_setting;
let t2 = self.str_toks(b);
let t3 = (self.size.mem_top - 12) as usize;
self.mem[t3].set_rh(t2);
self.begin_token_list(self.mem[(self.size.mem_top - 3) as usize].rh(), INSERTED);
}
}

pub fn ins_the_toks(&mut self) {
let t1 = self.the_toks();
let t2 = (self.size.mem_top - 12) as usize;
self.mem[t2].set_rh(t1);
self.begin_token_list(self.mem[(self.size.mem_top - 3) as usize].rh(), INSERTED);
}

pub fn expand(&mut self) {
let mut t: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut j: i32 = Default::default();
let mut cv_backup: i32 = Default::default();
let mut cvl_backup: i32 = Default::default();
let mut radix_backup: i32 = Default::default();
let mut co_backup: i32 = Default::default();
let mut backup_backup: i32 = Default::default();
let mut save_scanner_status: i32 = Default::default();
cv_backup = self.cur_val;
cvl_backup = self.cur_val_level;
radix_backup = self.radix;
co_backup = self.cur_order;
backup_backup = self.mem[(self.size.mem_top - 13) as usize].rh();
'reswitch_again1: loop {
if self.cur_cmd < CALL {
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.show_cur_cmd_chr();
}
match self.cur_cmd {
110 => { // top_bot_mark
t = self.cur_chr % 5;
if self.cur_chr >= 5 {
self.scan_register_num();
} else {
self.cur_val = 0;
}
if self.cur_val == 0 {
self.cur_ptr = self.cur_mark[(t - TOP_MARK_CODE) as usize];
} else {
self.find_sa_element(MARK_VAL, self.cur_val, false);
if self.cur_ptr != 0 {
if (t & 1 != 0) {
self.cur_ptr = self.mem[((self.cur_ptr + (t / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((self.cur_ptr + (t / 2)) + 1) as usize].lh();
}
}
}
if self.cur_ptr != 0 {
self.begin_token_list(self.cur_ptr, MARK_TEXT);
}
}
102 => { // expand_after
if self.cur_chr == 0 {
self.get_token();
t = self.cur_tok;
self.get_token();
if self.cur_cmd > MAX_COMMAND {
self.expand();
} else {
self.back_input();
}
self.cur_tok = t;
self.back_input();
} else {
self.get_token();
if (self.cur_cmd == IF_TEST) && (self.cur_chr != IF_CASE_CODE) {
self.cur_chr = self.cur_chr + UNLESS_CODE;
continue 'reswitch_again1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(694);
self.print_esc(784);
self.print(1379);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.print_char(39);
self.help_ptr = 1;
self.help_line[0] = 624;
self.back_error();
}
}
103 => { // no_expand
save_scanner_status = self.scanner_status;
self.scanner_status = NORMAL;
self.get_token();
self.scanner_status = save_scanner_status;
t = self.cur_tok;
self.back_input();
if t >= 4095 {
p = self.get_avail();
self.mem[p as usize].set_lh(4095 + FROZEN_DONT_EXPAND);
let t4 = p as usize;
let t5 = self.cur_input.loc_field;
self.mem[t4].set_rh(t5);
self.cur_input.start_field = p;
self.cur_input.loc_field = p;
}
}
107 => { // cs_name
r = self.get_avail();
p = r;
self.in_csname = self.in_csname + 1;
loop {
self.get_x_token();
if self.cur_cs == 0 {
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t7 = q as usize;
let t8 = self.cur_tok;
self.mem[t7].set_lh(t8);
p = q;
}
if self.cur_cs != 0 { break; } }
self.in_csname = self.in_csname - 1;
if self.cur_cmd != END_CS_NAME {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(634);
self.print_esc(508);
self.print(635);
self.help_ptr = 2;
self.help_line[1] = 636;
self.help_line[0] = 637;
self.back_error();
}
j = self.first;
p = self.mem[r as usize].rh();
while p != 0 {
if j >= self.max_buf_stack {
self.max_buf_stack = j + 1;
if self.max_buf_stack == self.size.buf_size {
self.overflow(257, self.size.buf_size);
}
}
let t11 = j as usize;
let t12 = (self.mem[p as usize].lh() % 256) as u8;
self.buffer[t11] = t12;
j = j + 1;
p = self.mem[p as usize].rh();
}
if j > (self.first + 1) {
self.no_new_control_sequence = false;
self.cur_cs = self.id_lookup(self.first, j - self.first);
self.no_new_control_sequence = true;
} else {
if j == self.first {
self.cur_cs = NULL_CS;
} else {
self.cur_cs = SINGLE_BASE + i32::from(self.buffer[self.first as usize]);
}
}
self.flush_list(r);
if self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0() == UNDEFINED_CS {
self.eq_define(self.cur_cs, RELAX, 256);
}
self.cur_tok = self.cur_cs + 4095;
self.back_input();
}
108 => { // convert
self.conv_toks();
}
109 => { // the
self.ins_the_toks();
}
105 => { // if_test
self.conditional();
}
106 => { // fi_or_else
if self.eqtb[(INT_BASE + TRACING_IFS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() <= 1 {
self.show_cur_cmd_chr();
}
}
if self.cur_chr > self.if_limit {
if self.if_limit == IF_CODE {
self.insert_relax();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(788);
self.print_cmd_chr(FI_OR_ELSE, self.cur_chr);
self.help_ptr = 1;
self.help_line[0] = 789;
self.error();
}
} else {
while self.cur_chr != FI_CODE {
self.pass_text();
}
if self.if_stack[self.in_open as usize] == self.cond_ptr {
self.if_warning();
}
p = self.cond_ptr;
self.if_line = self.mem[(p + 1) as usize].int();
self.cur_if = self.mem[p as usize].b1();
self.if_limit = self.mem[p as usize].b0();
self.cond_ptr = self.mem[p as usize].rh();
self.free_node(p, IF_NODE_SIZE);
}
}
104 => { // input
if self.cur_chr == 1 {
self.force_eof = true;
} else {
if self.cur_chr == 2 {
self.pseudo_start();
} else {
if self.name_in_progress {
self.insert_relax();
} else {
self.start_input();
}
}
}
}
_ => {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(628);
self.help_ptr = 5;
self.help_line[4] = 629;
self.help_line[3] = 630;
self.help_line[2] = 631;
self.help_line[1] = 632;
self.help_line[0] = 633;
self.error();
}
}
} else {
if self.cur_cmd < END_TEMPLATE {
self.macro_call();
} else {
self.cur_tok = 4095 + FROZEN_ENDV;
self.back_input();
}
}
break; }
self.cur_val = cv_backup;
self.cur_val_level = cvl_backup;
self.radix = radix_backup;
self.cur_order = co_backup;
self.mem[(self.size.mem_top - 13) as usize].set_rh(backup_backup);
}

pub fn x_token(&mut self) {
while self.cur_cmd > MAX_COMMAND {
self.expand();
self.get_next();
}
if self.cur_cs == 0 {
self.cur_tok = (self.cur_cmd * 256) + self.cur_chr;
} else {
self.cur_tok = 4095 + self.cur_cs;
}
}

pub fn scan_left_brace(&mut self) {
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
if self.cur_cmd != LEFT_BRACE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(666);
self.help_ptr = 4;
self.help_line[3] = 667;
self.help_line[2] = 668;
self.help_line[1] = 669;
self.help_line[0] = 670;
self.back_error();
self.cur_tok = LEFT_BRACE_TOKEN + 123;
self.cur_cmd = LEFT_BRACE;
self.cur_chr = 123;
self.align_state = self.align_state + 1;
}
}

pub fn scan_optional_equals(&mut self) {
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok != (OTHER_TOKEN + 61) {
self.back_input();
}
}

pub fn scan_keyword(&mut self, mut s: i32) -> bool {
let mut result: bool = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut k: i32 = Default::default();
p = self.size.mem_top - 13;
self.mem[p as usize].set_rh(0);
k = self.str_start[s as usize];
'exit_on1: {
while k < self.str_start[(s + 1) as usize] {
self.get_x_token();
if (self.cur_cs == 0) && ((self.cur_chr == i32::from(self.str_pool[k as usize])) || (self.cur_chr == ((i32::from(self.str_pool[k as usize]) - 97) + 65))) {
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t4 = q as usize;
let t5 = self.cur_tok;
self.mem[t4].set_lh(t5);
p = q;
k = k + 1;
} else {
if (self.cur_cmd != SPACER) || (p != (self.size.mem_top - 13)) {
self.back_input();
if p != (self.size.mem_top - 13) {
self.begin_token_list(self.mem[(self.size.mem_top - 13) as usize].rh(), BACKED_UP);
}
result = false;
break 'exit_on1;
}
}
}
self.flush_list(self.mem[(self.size.mem_top - 13) as usize].rh());
result = true;
}
result }

pub fn mu_error(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(671);
self.help_ptr = 1;
self.help_line[0] = 672;
self.error();
}

pub fn scan_int(&mut self) {
let mut negative: bool = Default::default();
let mut m: i32 = Default::default();
let mut d: i32 = Default::default();
let mut vacuous: bool = Default::default();
let mut ok_so_far: bool = Default::default();
self.radix = 0;
ok_so_far = true;
negative = false;
loop {
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok == (OTHER_TOKEN + 45) {
negative = !negative;
self.cur_tok = OTHER_TOKEN + 43;
}
if self.cur_tok != (OTHER_TOKEN + 43) { break; } }
if self.cur_tok == ALPHA_TOKEN {
self.get_token();
if self.cur_tok < 4095 {
self.cur_val = self.cur_chr;
if self.cur_cmd <= RIGHT_BRACE {
if self.cur_cmd == RIGHT_BRACE {
self.align_state = self.align_state + 1;
} else {
self.align_state = self.align_state - 1;
}
}
} else {
if self.cur_tok < (4095 + SINGLE_BASE) {
self.cur_val = (self.cur_tok - 4095) - ACTIVE_BASE;
} else {
self.cur_val = (self.cur_tok - 4095) - SINGLE_BASE;
}
}
if self.cur_val > 255 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(707);
self.help_ptr = 2;
self.help_line[1] = 708;
self.help_line[0] = 709;
self.cur_val = 48;
self.back_error();
} else {
self.get_x_token();
if self.cur_cmd != SPACER {
self.back_input();
}
}
} else {
if (self.cur_cmd >= MIN_INTERNAL) && (self.cur_cmd <= MAX_INTERNAL) {
self.scan_something_internal(INT_VAL, false);
} else {
self.radix = 10;
m = 214748364;
if self.cur_tok == OCTAL_TOKEN {
self.radix = 8;
m = 268435456;
self.get_x_token();
} else {
if self.cur_tok == HEX_TOKEN {
self.radix = 16;
m = 134217728;
self.get_x_token();
}
}
vacuous = true;
self.cur_val = 0;
'done_on3: {
loop {
if ((self.cur_tok < (ZERO_TOKEN + self.radix)) && (self.cur_tok >= ZERO_TOKEN)) && (self.cur_tok <= (ZERO_TOKEN + 9)) {
d = self.cur_tok - ZERO_TOKEN;
} else {
if self.radix == 16 {
if (self.cur_tok <= (A_TOKEN + 5)) && (self.cur_tok >= A_TOKEN) {
d = (self.cur_tok - A_TOKEN) + 10;
} else {
if (self.cur_tok <= (OTHER_A_TOKEN + 5)) && (self.cur_tok >= OTHER_A_TOKEN) {
d = (self.cur_tok - OTHER_A_TOKEN) + 10;
} else {
break 'done_on3;
}
}
} else {
break 'done_on3;
}
}
vacuous = false;
if (self.cur_val >= m) && (((self.cur_val > m) || (d > 7)) || (self.radix != 10)) {
if ok_so_far {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(710);
self.help_ptr = 2;
self.help_line[1] = 711;
self.help_line[0] = 712;
self.error();
self.cur_val = 2147483647;
ok_so_far = false;
}
} else {
self.cur_val = (self.cur_val * self.radix) + d;
}
self.get_x_token();
}
}
if vacuous {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(673);
self.help_ptr = 3;
self.help_line[2] = 674;
self.help_line[1] = 675;
self.help_line[0] = 676;
self.back_error();
} else {
if self.cur_cmd != SPACER {
self.back_input();
}
}
}
}
if negative {
self.cur_val = -self.cur_val;
}
}

pub fn scan_eight_bit_int(&mut self) {
self.scan_int();
if (self.cur_val < 0) || (self.cur_val > 255) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(696);
self.help_ptr = 2;
self.help_line[1] = 697;
self.help_line[0] = 698;
self.int_error(self.cur_val);
self.cur_val = 0;
}
}

pub fn scan_char_num(&mut self) {
self.scan_int();
if (self.cur_val < 0) || (self.cur_val > 255) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(699);
self.help_ptr = 2;
self.help_line[1] = 700;
self.help_line[0] = 698;
self.int_error(self.cur_val);
self.cur_val = 0;
}
}

pub fn scan_four_bit_int(&mut self) {
self.scan_int();
if (self.cur_val < 0) || (self.cur_val > 15) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(701);
self.help_ptr = 2;
self.help_line[1] = 702;
self.help_line[0] = 698;
self.int_error(self.cur_val);
self.cur_val = 0;
}
}

pub fn scan_fifteen_bit_int(&mut self) {
self.scan_int();
if (self.cur_val < 0) || (self.cur_val > 32767) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(703);
self.help_ptr = 2;
self.help_line[1] = 704;
self.help_line[0] = 698;
self.int_error(self.cur_val);
self.cur_val = 0;
}
}

pub fn scan_twenty_seven_bit_int(&mut self) {
self.scan_int();
if (self.cur_val < 0) || (self.cur_val > 134217727) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(705);
self.help_ptr = 2;
self.help_line[1] = 706;
self.help_line[0] = 698;
self.int_error(self.cur_val);
self.cur_val = 0;
}
}

pub fn scan_general_text(&mut self) {
let mut s: i32 = Default::default();
let mut w: i32 = Default::default();
let mut d: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut unbalance: i32 = Default::default();
s = self.scanner_status;
w = self.warning_index;
d = self.def_ref;
self.scanner_status = ABSORBING;
self.warning_index = self.cur_cs;
self.def_ref = self.get_avail();
let t2 = self.def_ref as usize;
self.mem[t2].set_lh(0);
p = self.def_ref;
self.scan_left_brace();
unbalance = 1;
'found_on1: {
loop {
self.get_token();
if self.cur_tok < RIGHT_BRACE_LIMIT {
if self.cur_cmd < RIGHT_BRACE {
unbalance = unbalance + 1;
} else {
unbalance = unbalance - 1;
if unbalance == 0 {
break 'found_on1;
}
}
}
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t4 = q as usize;
let t5 = self.cur_tok;
self.mem[t4].set_lh(t5);
p = q;
}
}
q = self.mem[self.def_ref as usize].rh();
let t6 = self.def_ref as usize;
let t7 = self.avail;
self.mem[t6].set_rh(t7);
self.avail = self.def_ref;
self.dyn_used = self.dyn_used - 1;
if q == 0 {
self.cur_val = self.size.mem_top - 3;
} else {
self.cur_val = p;
}
self.mem[(self.size.mem_top - 3) as usize].set_rh(q);
self.scanner_status = s;
self.warning_index = w;
self.def_ref = d;
}

pub fn get_x_or_protected(&mut self) {
'exit_on1: {
loop {
self.get_token();
if self.cur_cmd <= MAX_COMMAND {
break 'exit_on1;
}
if (self.cur_cmd >= CALL) && (self.cur_cmd < END_TEMPLATE) {
if self.mem[self.mem[self.cur_chr as usize].rh() as usize].lh() == PROTECTED_TOKEN {
break 'exit_on1;
}
}
self.expand();
}
}
}

pub fn scan_expr(&mut self) {
let mut a: bool = Default::default();
let mut b: bool = Default::default();
let mut l: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut o: i32 = Default::default();
let mut e: i32 = Default::default();
let mut t: i32 = Default::default();
let mut f: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
l = self.cur_val_level;
a = self.arith_error;
b = false;
p = 0;
self.expand_depth_count = self.expand_depth_count + 1;
if self.expand_depth_count >= self.size.expand_depth {
self.overflow(1388, self.size.expand_depth);
}
'restart_again1: loop {
r = EXPR_NONE;
e = 0;
s = EXPR_NONE;
t = 0;
n = 0;
'continue_again1: loop {
if s == EXPR_NONE {
o = l;
} else {
o = INT_VAL;
}
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok == (OTHER_TOKEN + 40) {
q = self.get_node(EXPR_NODE_SIZE);
self.mem[q as usize].set_rh(p);
self.mem[q as usize].set_b0(l);
self.mem[q as usize].set_b1((4 * s) + r);
self.mem[(q + 1) as usize].set_int(e);
self.mem[(q + 2) as usize].set_int(t);
self.mem[(q + 3) as usize].set_int(n);
p = q;
l = o;
continue 'restart_again1;
}
self.back_input();
if o == INT_VAL {
self.scan_int();
} else {
if o == DIMEN_VAL {
self.scan_dimen(false, false, false);
} else {
if o == GLUE_VAL {
self.scan_normal_glue();
} else {
self.scan_mu_glue();
}
}
}
f = self.cur_val;
'found_again1: loop {
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok == (OTHER_TOKEN + 43) {
o = EXPR_ADD;
} else {
if self.cur_tok == (OTHER_TOKEN + 45) {
o = EXPR_SUB;
} else {
if self.cur_tok == (OTHER_TOKEN + 42) {
o = EXPR_MULT;
} else {
if self.cur_tok == (OTHER_TOKEN + 47) {
o = EXPR_DIV;
} else {
o = EXPR_NONE;
if p == 0 {
if self.cur_cmd != RELAX {
self.back_input();
}
} else {
if self.cur_tok != (OTHER_TOKEN + 41) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1390);
self.help_ptr = 1;
self.help_line[0] = 1391;
self.back_error();
}
}
}
}
}
}
self.arith_error = b;
if (l == INT_VAL) || (s > EXPR_SUB) {
if (f > 2147483647) || (f < (-2147483647)) {
self.arith_error = true;
f = 0;
}
} else {
if l == DIMEN_VAL {
if f.abs() > 1073741823 {
self.arith_error = true;
f = 0;
}
} else {
if ((self.mem[(f + WIDTH_OFFSET) as usize].int().abs() > 1073741823) || (self.mem[(f + 2) as usize].int().abs() > 1073741823)) || (self.mem[(f + 3) as usize].int().abs() > 1073741823) {
self.arith_error = true;
self.delete_glue_ref(f);
f = self.new_spec(self.size.mem_bot);
}
}
}
match s {
0 => { // expr_none
if (l >= GLUE_VAL) && (o != EXPR_NONE) {
t = self.new_spec(f);
self.delete_glue_ref(f);
if self.mem[(t + 2) as usize].int() == 0 {
self.mem[t as usize].set_b0(NORMAL);
}
if self.mem[(t + 3) as usize].int() == 0 {
self.mem[t as usize].set_b1(NORMAL);
}
} else {
t = f;
}
}
3 => { // expr_mult
if o == EXPR_DIV {
n = f;
o = EXPR_SCALE;
} else {
if l == INT_VAL {
t = self.mult_and_add(t, f, 0, 2147483647);
} else {
if l == DIMEN_VAL {
t = self.mult_and_add(t, f, 0, 1073741823);
} else {
let t11 = self.mult_and_add(self.mem[(t + WIDTH_OFFSET) as usize].int(), f, 0, 1073741823);
let t12 = (t + WIDTH_OFFSET) as usize;
self.mem[t12].set_int(t11);
let t13 = self.mult_and_add(self.mem[(t + 2) as usize].int(), f, 0, 1073741823);
let t14 = (t + 2) as usize;
self.mem[t14].set_int(t13);
let t15 = self.mult_and_add(self.mem[(t + 3) as usize].int(), f, 0, 1073741823);
let t16 = (t + 3) as usize;
self.mem[t16].set_int(t15);
}
}
}
}
4 => { // expr_div
if l < GLUE_VAL {
t = self.quotient(t, f);
} else {
let t17 = self.quotient(self.mem[(t + WIDTH_OFFSET) as usize].int(), f);
let t18 = (t + WIDTH_OFFSET) as usize;
self.mem[t18].set_int(t17);
let t19 = self.quotient(self.mem[(t + 2) as usize].int(), f);
let t20 = (t + 2) as usize;
self.mem[t20].set_int(t19);
let t21 = self.quotient(self.mem[(t + 3) as usize].int(), f);
let t22 = (t + 3) as usize;
self.mem[t22].set_int(t21);
}
}
5 => { // expr_scale
if l == INT_VAL {
t = self.fract(t, n, f, 2147483647);
} else {
if l == DIMEN_VAL {
t = self.fract(t, n, f, 1073741823);
} else {
let t23 = self.fract(self.mem[(t + WIDTH_OFFSET) as usize].int(), n, f, 1073741823);
let t24 = (t + WIDTH_OFFSET) as usize;
self.mem[t24].set_int(t23);
let t25 = self.fract(self.mem[(t + 2) as usize].int(), n, f, 1073741823);
let t26 = (t + 2) as usize;
self.mem[t26].set_int(t25);
let t27 = self.fract(self.mem[(t + 3) as usize].int(), n, f, 1073741823);
let t28 = (t + 3) as usize;
self.mem[t28].set_int(t27);
}
}
}
_ => {
}
}
if o > EXPR_SUB {
s = o;
} else {
s = EXPR_NONE;
if r == EXPR_NONE {
e = t;
} else {
if l == INT_VAL {
e = self.add_or_sub(e, t, 2147483647, r == EXPR_SUB);
} else {
if l == DIMEN_VAL {
e = self.add_or_sub(e, t, 1073741823, r == EXPR_SUB);
} else {
let t29 = self.add_or_sub(self.mem[(e + WIDTH_OFFSET) as usize].int(), self.mem[(t + WIDTH_OFFSET) as usize].int(), 1073741823, r == EXPR_SUB);
let t30 = (e + WIDTH_OFFSET) as usize;
self.mem[t30].set_int(t29);
if self.mem[e as usize].b0() == self.mem[t as usize].b0() {
let t31 = self.add_or_sub(self.mem[(e + 2) as usize].int(), self.mem[(t + 2) as usize].int(), 1073741823, r == EXPR_SUB);
let t32 = (e + 2) as usize;
self.mem[t32].set_int(t31);
} else {
if (self.mem[e as usize].b0() < self.mem[t as usize].b0()) && (self.mem[(t + 2) as usize].int() != 0) {
let t33 = (e + 2) as usize;
let t34 = self.mem[(t + 2) as usize].int();
self.mem[t33].set_int(t34);
let t35 = e as usize;
let t36 = self.mem[t as usize].b0();
self.mem[t35].set_b0(t36);
}
}
if self.mem[e as usize].b1() == self.mem[t as usize].b1() {
let t37 = self.add_or_sub(self.mem[(e + 3) as usize].int(), self.mem[(t + 3) as usize].int(), 1073741823, r == EXPR_SUB);
let t38 = (e + 3) as usize;
self.mem[t38].set_int(t37);
} else {
if (self.mem[e as usize].b1() < self.mem[t as usize].b1()) && (self.mem[(t + 3) as usize].int() != 0) {
let t39 = (e + 3) as usize;
let t40 = self.mem[(t + 3) as usize].int();
self.mem[t39].set_int(t40);
let t41 = e as usize;
let t42 = self.mem[t as usize].b1();
self.mem[t41].set_b1(t42);
}
}
self.delete_glue_ref(t);
if self.mem[(e + 2) as usize].int() == 0 {
self.mem[e as usize].set_b0(NORMAL);
}
if self.mem[(e + 3) as usize].int() == 0 {
self.mem[e as usize].set_b1(NORMAL);
}
}
}
}
r = o;
}
b = self.arith_error;
if o != EXPR_NONE {
continue 'continue_again1;
}
if p != 0 {
f = e;
q = p;
e = self.mem[(q + 1) as usize].int();
t = self.mem[(q + 2) as usize].int();
n = self.mem[(q + 3) as usize].int();
s = self.mem[q as usize].b1() / 4;
r = self.mem[q as usize].b1() % 4;
l = self.mem[q as usize].b0();
p = self.mem[q as usize].rh();
self.free_node(q, EXPR_NODE_SIZE);
continue 'found_again1;
}
break; }
break; }
break; }
self.expand_depth_count = self.expand_depth_count - 1;
if b {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1223);
self.help_ptr = 2;
self.help_line[1] = 1389;
self.help_line[0] = 1225;
self.error();
if l >= GLUE_VAL {
self.delete_glue_ref(e);
e = self.size.mem_bot;
let t47 = e as usize;
let t48 = self.mem[e as usize].rh() + 1;
self.mem[t47].set_rh(t48);
} else {
e = 0;
}
}
self.arith_error = a;
self.cur_val = e;
self.cur_val_level = l;
}

pub fn scan_normal_glue(&mut self) {
self.scan_glue(GLUE_VAL);
}

pub fn scan_mu_glue(&mut self) {
self.scan_glue(MU_VAL);
}

pub fn scan_font_ident(&mut self) {
let mut f: i32 = Default::default();
let mut m: i32 = Default::default();
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_cmd == DEF_FONT {
f = self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh();
} else {
if self.cur_cmd == SET_FONT {
f = self.cur_chr;
} else {
if self.cur_cmd == DEF_FAMILY {
m = self.cur_chr;
self.scan_four_bit_int();
f = self.eqtb[(m + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(828);
self.help_ptr = 2;
self.help_line[1] = 829;
self.help_line[0] = 830;
self.back_error();
f = FONT_BASE;
}
}
}
self.cur_val = f;
}

pub fn find_font_dimen(&mut self, mut writing: bool) {
let mut f: i32 = Default::default();
let mut n: i32 = Default::default();
self.scan_int();
n = self.cur_val;
self.scan_font_ident();
f = self.cur_val;
if n <= 0 {
self.cur_val = self.fmem_ptr;
} else {
if ((writing && (n <= SPACE_SHRINK_CODE)) && (n >= SPACE_CODE)) && (self.font_glue[(f - FONT_BASE) as usize] != 0) {
self.delete_glue_ref(self.font_glue[(f - FONT_BASE) as usize]);
let t1 = (f - FONT_BASE) as usize;
self.font_glue[t1] = 0;
}
if n > self.font_params[(f - FONT_BASE) as usize] {
if f < self.font_ptr {
self.cur_val = self.fmem_ptr;
} else {
loop {
if self.fmem_ptr == self.size.font_mem_size {
self.overflow(835, self.size.font_mem_size);
}
let t2 = self.fmem_ptr as usize;
self.font_info[t2].set_int(0);
self.fmem_ptr = self.fmem_ptr + 1;
let t3 = (f - FONT_BASE) as usize;
let t4 = self.font_params[(f - FONT_BASE) as usize] + 1;
self.font_params[t3] = t4;
if n == self.font_params[(f - FONT_BASE) as usize] { break; } }
self.cur_val = self.fmem_ptr - 1;
}
} else {
self.cur_val = n + self.param_base[(f - FONT_BASE) as usize];
}
}
if self.cur_val == self.fmem_ptr {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(813);
self.print_esc(self.hash[(FONT_ID_BASE + f - HASH_BASE) as usize].rh());
self.print(831);
self.print_int(self.font_params[(f - FONT_BASE) as usize]);
self.print(832);
self.help_ptr = 2;
self.help_line[1] = 833;
self.help_line[0] = 834;
self.error();
}
}

pub fn scan_something_internal(&mut self, mut level: i32, mut negative: bool) {
let mut m: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut tx: i32 = Default::default();
let mut i: Word = Default::default();
let mut p: i32 = Default::default();
m = self.cur_chr;
'exit_on1: {
match self.cur_cmd {
85 => { // def_code
self.scan_char_num();
if m == MATH_CODE_BASE {
self.cur_val = self.eqtb[(MATH_CODE_BASE + self.cur_val - ACTIVE_BASE) as usize].rh() - 0;
self.cur_val_level = INT_VAL;
} else {
if m < MATH_CODE_BASE {
self.cur_val = self.eqtb[(m + self.cur_val - ACTIVE_BASE) as usize].rh();
self.cur_val_level = INT_VAL;
} else {
self.cur_val = self.eqtb[(m + self.cur_val - ACTIVE_BASE) as usize].int();
self.cur_val_level = INT_VAL;
}
}
}
71 | 72 | 86 | 87 | 88 => { // toks_register, assign_toks, def_family, set_font, def_font
if level != TOK_VAL {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(673);
self.help_ptr = 3;
self.help_line[2] = 674;
self.help_line[1] = 675;
self.help_line[0] = 676;
self.back_error();
self.cur_val = 0;
self.cur_val_level = DIMEN_VAL;
} else {
if self.cur_cmd <= ASSIGN_TOKS {
if self.cur_cmd < ASSIGN_TOKS {
if m == self.size.mem_bot {
self.scan_register_num();
if self.cur_val < 256 {
self.cur_val = self.eqtb[(TOKS_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(TOK_VAL, self.cur_val, false);
if self.cur_ptr == 0 {
self.cur_val = 0;
} else {
self.cur_val = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
} else {
self.cur_val = self.mem[(m + 1) as usize].rh();
}
} else {
self.cur_val = self.eqtb[(m - ACTIVE_BASE) as usize].rh();
}
self.cur_val_level = TOK_VAL;
} else {
self.back_input();
self.scan_font_ident();
self.cur_val = FONT_ID_BASE + self.cur_val;
self.cur_val_level = IDENT_VAL;
}
}
}
73 => { // assign_int
self.cur_val = self.eqtb[(m - ACTIVE_BASE) as usize].int();
self.cur_val_level = INT_VAL;
}
74 => { // assign_dimen
self.cur_val = self.eqtb[(m - ACTIVE_BASE) as usize].int();
self.cur_val_level = DIMEN_VAL;
}
75 => { // assign_glue
self.cur_val = self.eqtb[(m - ACTIVE_BASE) as usize].rh();
self.cur_val_level = GLUE_VAL;
}
76 => { // assign_mu_glue
self.cur_val = self.eqtb[(m - ACTIVE_BASE) as usize].rh();
self.cur_val_level = MU_VAL;
}
79 => { // set_aux
if self.cur_list.mode_field.abs() != m {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(689);
self.print_cmd_chr(SET_AUX, m);
self.help_ptr = 4;
self.help_line[3] = 690;
self.help_line[2] = 691;
self.help_line[1] = 692;
self.help_line[0] = 693;
self.error();
if level != TOK_VAL {
self.cur_val = 0;
self.cur_val_level = DIMEN_VAL;
} else {
self.cur_val = 0;
self.cur_val_level = INT_VAL;
}
} else {
if m == VMODE {
self.cur_val = self.cur_list.aux_field.int();
self.cur_val_level = DIMEN_VAL;
} else {
self.cur_val = self.cur_list.aux_field.lh();
self.cur_val_level = INT_VAL;
}
}
}
80 => { // set_prev_graf
if self.cur_list.mode_field == 0 {
self.cur_val = 0;
self.cur_val_level = INT_VAL;
} else {
let t9 = self.nest_ptr as usize;
let t10 = self.cur_list;
self.nest[t9] = t10;
p = self.nest_ptr;
while self.nest[p as usize].mode_field.abs() != VMODE {
p = p - 1;
}
self.cur_val = self.nest[p as usize].pg_field;
self.cur_val_level = INT_VAL;
}
}
82 => { // set_page_int
if m == 0 {
self.cur_val = self.dead_cycles;
} else {
if m == 2 {
self.cur_val = self.interaction;
} else {
self.cur_val = self.insert_penalties;
}
}
self.cur_val_level = INT_VAL;
}
81 => { // set_page_dimen
if (self.page_contents == EMPTY) && (!self.output_active) {
if m == 0 {
self.cur_val = 1073741823;
} else {
self.cur_val = 0;
}
} else {
self.cur_val = self.page_so_far[m as usize];
}
self.cur_val_level = DIMEN_VAL;
}
84 => { // set_shape
if m > PAR_SHAPE_LOC {
self.scan_int();
if (self.eqtb[(m - ACTIVE_BASE) as usize].rh() == 0) || (self.cur_val < 0) {
self.cur_val = 0;
} else {
if self.cur_val > self.mem[(self.eqtb[(m - ACTIVE_BASE) as usize].rh() + 1) as usize].int() {
self.cur_val = self.mem[(self.eqtb[(m - ACTIVE_BASE) as usize].rh() + 1) as usize].int();
}
self.cur_val = self.mem[((self.eqtb[(m - ACTIVE_BASE) as usize].rh() + self.cur_val) + 1) as usize].int();
}
} else {
if self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() == 0 {
self.cur_val = 0;
} else {
self.cur_val = self.mem[self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() as usize].lh();
}
}
self.cur_val_level = INT_VAL;
}
83 => { // set_box_dimen
self.scan_register_num();
if self.cur_val < 256 {
q = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
q = 0;
} else {
q = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
if q == 0 {
self.cur_val = 0;
} else {
self.cur_val = self.mem[(q + m) as usize].int();
}
self.cur_val_level = DIMEN_VAL;
}
68 | 69 => { // char_given, math_given
self.cur_val = self.cur_chr;
self.cur_val_level = INT_VAL;
}
77 => { // assign_font_dimen
self.find_font_dimen(false);
let t11 = self.fmem_ptr as usize;
self.font_info[t11].set_int(0);
self.cur_val = self.font_info[self.cur_val as usize].int();
self.cur_val_level = DIMEN_VAL;
}
78 => { // assign_font_int
self.scan_font_ident();
if m >= LTX_BASE {
self.ltx_font_int(m);
} else {
if m == 0 {
self.cur_val = self.hyphen_char[(self.cur_val - FONT_BASE) as usize];
self.cur_val_level = INT_VAL;
} else {
self.cur_val = self.skew_char[(self.cur_val - FONT_BASE) as usize];
self.cur_val_level = INT_VAL;
}
}
}
89 => { // register
if (m < self.size.mem_bot) || (m > ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1)) {
self.cur_val_level = self.mem[m as usize].b0() / 16;
if self.cur_val_level < GLUE_VAL {
self.cur_val = self.mem[(m + 2) as usize].int();
} else {
self.cur_val = self.mem[(m + 1) as usize].rh();
}
} else {
self.scan_register_num();
self.cur_val_level = m - self.size.mem_bot;
if self.cur_val > 255 {
self.find_sa_element(self.cur_val_level, self.cur_val, false);
if self.cur_ptr == 0 {
if self.cur_val_level < GLUE_VAL {
self.cur_val = 0;
} else {
self.cur_val = self.size.mem_bot;
}
} else {
if self.cur_val_level < GLUE_VAL {
self.cur_val = self.mem[(self.cur_ptr + 2) as usize].int();
} else {
self.cur_val = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
} else {
match self.cur_val_level {
0 => { // int_val
self.cur_val = self.eqtb[(COUNT_BASE + self.cur_val - ACTIVE_BASE) as usize].int();
}
1 => { // dimen_val
self.cur_val = self.eqtb[(SCALED_BASE + self.cur_val - ACTIVE_BASE) as usize].int();
}
2 => { // glue_val
self.cur_val = self.eqtb[(SKIP_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
}
3 => { // mu_val
self.cur_val = self.eqtb[(MU_SKIP_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
}
_ => {
}
}
}
}
}
70 => { // last_item
if m >= LTX_BASE {
self.ltx_last_item(m);
} else {
if m >= INPUT_LINE_NO_CODE {
if m >= ETEX_GLUE {
if m < ETEX_MU {
match m {
23 => { // mu_to_glue_code
self.scan_mu_glue();
}
_ => {
}
}
self.cur_val_level = GLUE_VAL;
} else {
if m < ETEX_EXPR {
match m {
24 => { // glue_to_mu_code
self.scan_normal_glue();
}
_ => {
}
}
self.cur_val_level = MU_VAL;
} else {
self.cur_val_level = (m - ETEX_EXPR) + INT_VAL;
self.scan_expr();
}
}
while self.cur_val_level > level {
if self.cur_val_level == GLUE_VAL {
m = self.cur_val;
self.cur_val = self.mem[(m + WIDTH_OFFSET) as usize].int();
self.delete_glue_ref(m);
} else {
if self.cur_val_level == MU_VAL {
self.mu_error();
}
}
self.cur_val_level = self.cur_val_level - 1;
}
if negative {
if self.cur_val_level >= GLUE_VAL {
m = self.cur_val;
self.cur_val = self.new_spec(m);
self.delete_glue_ref(m);
let t12 = (self.cur_val + WIDTH_OFFSET) as usize;
let t13 = -self.mem[(self.cur_val + WIDTH_OFFSET) as usize].int();
self.mem[t12].set_int(t13);
let t14 = (self.cur_val + 2) as usize;
let t15 = -self.mem[(self.cur_val + 2) as usize].int();
self.mem[t14].set_int(t15);
let t16 = (self.cur_val + 3) as usize;
let t17 = -self.mem[(self.cur_val + 3) as usize].int();
self.mem[t16].set_int(t17);
} else {
self.cur_val = -self.cur_val;
}
}
break 'exit_on1;
} else {
if m >= ETEX_DIM {
match m {
14 | 15 | 16 | 17 => { // font_char_wd_code, font_char_ht_code, font_char_dp_code, font_char_ic_code
self.scan_font_ident();
q = self.cur_val;
self.scan_char_num();
if (i32::from(self.font_bc[(q - FONT_BASE) as usize]) <= self.cur_val) && (i32::from(self.font_ec[(q - FONT_BASE) as usize]) >= self.cur_val) {
i = self.font_info[((self.char_base[(q - FONT_BASE) as usize] + self.cur_val) + MIN_QUARTERWORD) as usize];
match m {
14 => { // font_char_wd_code
self.cur_val = self.font_info[(self.width_base[(q - FONT_BASE) as usize] + i.b0()) as usize].int();
}
15 => { // font_char_ht_code
self.cur_val = self.font_info[(self.height_base[(q - FONT_BASE) as usize] + ((i.b1() - MIN_QUARTERWORD) / 16)) as usize].int();
}
16 => { // font_char_dp_code
self.cur_val = self.font_info[(self.depth_base[(q - FONT_BASE) as usize] + ((i.b1() - MIN_QUARTERWORD) % 16)) as usize].int();
}
17 => { // font_char_ic_code
self.cur_val = self.font_info[(self.italic_base[(q - FONT_BASE) as usize] + ((i.b2() - MIN_QUARTERWORD) / 4)) as usize].int();
}
_ => {
}
}
} else {
self.cur_val = 0;
}
}
18 | 19 | 20 => { // par_shape_length_code, par_shape_indent_code, par_shape_dimen_code
q = self.cur_chr - PAR_SHAPE_LENGTH_CODE;
self.scan_int();
if (self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() == 0) || (self.cur_val <= 0) {
self.cur_val = 0;
} else {
if q == 2 {
q = self.cur_val % 2;
self.cur_val = (self.cur_val + q) / 2;
}
if self.cur_val > self.mem[self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() as usize].lh() {
self.cur_val = self.mem[self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() as usize].lh();
}
self.cur_val = self.mem[((self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * self.cur_val)) - q) as usize].int();
}
self.cur_val_level = DIMEN_VAL;
}
21 | 22 => { // glue_stretch_code, glue_shrink_code
self.scan_normal_glue();
q = self.cur_val;
if m == GLUE_STRETCH_CODE {
self.cur_val = self.mem[(q + 2) as usize].int();
} else {
self.cur_val = self.mem[(q + 3) as usize].int();
}
self.delete_glue_ref(q);
}
_ => {
}
}
self.cur_val_level = DIMEN_VAL;
} else {
match m {
4 => { // input_line_no_code
self.cur_val = self.line;
}
5 => { // badness_code
self.cur_val = self.last_badness;
}
6 => { // etex_version_code
self.cur_val = ETEX_VERSION;
}
7 => { // current_group_level_code
self.cur_val = self.cur_level - LEVEL_ONE;
}
8 => { // current_group_type_code
self.cur_val = self.cur_group;
}
9 => { // current_if_level_code
q = self.cond_ptr;
self.cur_val = 0;
while q != 0 {
self.cur_val = self.cur_val + 1;
q = self.mem[q as usize].rh();
}
}
10 => { // current_if_type_code
if self.cond_ptr == 0 {
self.cur_val = 0;
} else {
if self.cur_if < UNLESS_CODE {
self.cur_val = self.cur_if + 1;
} else {
self.cur_val = -((self.cur_if - UNLESS_CODE) + 1);
}
}
}
11 => { // current_if_branch_code
if (self.if_limit == OR_CODE) || (self.if_limit == ELSE_CODE) {
self.cur_val = 1;
} else {
if self.if_limit == FI_CODE {
self.cur_val = -1;
} else {
self.cur_val = 0;
}
}
}
12 | 13 => { // glue_stretch_order_code, glue_shrink_order_code
self.scan_normal_glue();
q = self.cur_val;
if m == GLUE_STRETCH_ORDER_CODE {
self.cur_val = self.mem[q as usize].b0();
} else {
self.cur_val = self.mem[q as usize].b1();
}
self.delete_glue_ref(q);
}
_ => {
}
}
self.cur_val_level = INT_VAL;
}
}
} else {
if self.cur_chr == GLUE_VAL {
self.cur_val = self.size.mem_bot;
} else {
self.cur_val = 0;
}
tx = self.cur_list.tail_field;
if !(tx >= self.hi_mem_min) {
if (self.mem[tx as usize].b0() == MATH_NODE) && (self.mem[tx as usize].b1() == END_M_CODE) {
r = self.cur_list.head_field;
loop {
q = r;
r = self.mem[q as usize].rh();
if r == tx { break; } }
tx = q;
}
}
if self.cur_chr == LAST_NODE_TYPE_CODE {
self.cur_val_level = INT_VAL;
if (tx == self.cur_list.head_field) || (self.cur_list.mode_field == 0) {
self.cur_val = -1;
}
} else {
self.cur_val_level = self.cur_chr;
}
if (!(tx >= self.hi_mem_min)) && (self.cur_list.mode_field != 0) {
match self.cur_chr {
0 => { // int_val
if self.mem[tx as usize].b0() == PENALTY_NODE {
self.cur_val = self.mem[(tx + 1) as usize].int();
}
}
1 => { // dimen_val
if self.mem[tx as usize].b0() == KERN_NODE {
self.cur_val = self.mem[(tx + WIDTH_OFFSET) as usize].int();
}
}
2 => { // glue_val
if self.mem[tx as usize].b0() == GLUE_NODE {
self.cur_val = self.mem[(tx + 1) as usize].lh();
if self.mem[tx as usize].b1() == MU_GLUE {
self.cur_val_level = MU_VAL;
}
}
}
3 => { // last_node_type_code
if self.mem[tx as usize].b0() <= UNSET_NODE {
self.cur_val = self.mem[tx as usize].b0() + 1;
} else {
self.cur_val = UNSET_NODE + 2;
}
}
_ => {
}
}
} else {
if (self.cur_list.mode_field == VMODE) && (tx == self.cur_list.head_field) {
match self.cur_chr {
0 => { // int_val
self.cur_val = self.last_penalty;
}
1 => { // dimen_val
self.cur_val = self.last_kern;
}
2 => { // glue_val
if self.last_glue != 268435455 {
self.cur_val = self.last_glue;
}
}
3 => { // last_node_type_code
self.cur_val = self.last_node_type;
}
_ => {
}
}
}
}
}
}
}
_ => {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(694);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.print(695);
self.print_esc(541);
self.help_ptr = 1;
self.help_line[0] = 693;
self.error();
if level != TOK_VAL {
self.cur_val = 0;
self.cur_val_level = DIMEN_VAL;
} else {
self.cur_val = 0;
self.cur_val_level = INT_VAL;
}
}
}
while self.cur_val_level > level {
if self.cur_val_level == GLUE_VAL {
self.cur_val = self.mem[(self.cur_val + WIDTH_OFFSET) as usize].int();
} else {
if self.cur_val_level == MU_VAL {
self.mu_error();
}
}
self.cur_val_level = self.cur_val_level - 1;
}
if negative {
if self.cur_val_level >= GLUE_VAL {
self.cur_val = self.new_spec(self.cur_val);
let t19 = (self.cur_val + WIDTH_OFFSET) as usize;
let t20 = -self.mem[(self.cur_val + WIDTH_OFFSET) as usize].int();
self.mem[t19].set_int(t20);
let t21 = (self.cur_val + 2) as usize;
let t22 = -self.mem[(self.cur_val + 2) as usize].int();
self.mem[t21].set_int(t22);
let t23 = (self.cur_val + 3) as usize;
let t24 = -self.mem[(self.cur_val + 3) as usize].int();
self.mem[t23].set_int(t24);
} else {
self.cur_val = -self.cur_val;
}
} else {
if (self.cur_val_level >= GLUE_VAL) && (self.cur_val_level <= MU_VAL) {
let t25 = self.cur_val as usize;
let t26 = self.mem[self.cur_val as usize].rh() + 1;
self.mem[t25].set_rh(t26);
}
}
}
}

pub fn scan_dimen(&mut self, mut mu: bool, mut inf: bool, mut shortcut: bool) {
let mut negative: bool = Default::default();
let mut f: i32 = Default::default();
let mut num: i32 = Default::default();
let mut denom: i32 = Default::default();
let mut k: i32 = Default::default();
let mut kk: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut v: i32 = Default::default();
let mut save_cur_val: i32 = Default::default();
f = 0;
self.arith_error = false;
self.cur_order = NORMAL;
negative = false;
'attach_sign_on1: {
if !shortcut {
negative = false;
loop {
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok == (OTHER_TOKEN + 45) {
negative = !negative;
self.cur_tok = OTHER_TOKEN + 43;
}
if self.cur_tok != (OTHER_TOKEN + 43) { break; } }
if (self.cur_cmd >= MIN_INTERNAL) && (self.cur_cmd <= MAX_INTERNAL) {
if mu {
self.scan_something_internal(MU_VAL, false);
if self.cur_val_level >= GLUE_VAL {
v = self.mem[(self.cur_val + WIDTH_OFFSET) as usize].int();
self.delete_glue_ref(self.cur_val);
self.cur_val = v;
}
if self.cur_val_level == MU_VAL {
break 'attach_sign_on1;
}
if self.cur_val_level != INT_VAL {
self.mu_error();
}
} else {
self.scan_something_internal(DIMEN_VAL, false);
if self.cur_val_level == DIMEN_VAL {
break 'attach_sign_on1;
}
}
} else {
self.back_input();
if self.cur_tok == CONTINENTAL_POINT_TOKEN {
self.cur_tok = POINT_TOKEN;
}
if self.cur_tok != POINT_TOKEN {
self.scan_int();
} else {
self.radix = 10;
self.cur_val = 0;
}
if self.cur_tok == CONTINENTAL_POINT_TOKEN {
self.cur_tok = POINT_TOKEN;
}
if (self.radix == 10) && (self.cur_tok == POINT_TOKEN) {
k = 0;
p = 0;
self.get_token();
'done1_on2: {
loop {
self.get_x_token();
if (self.cur_tok > (ZERO_TOKEN + 9)) || (self.cur_tok < ZERO_TOKEN) {
break 'done1_on2;
}
if k < 17 {
q = self.get_avail();
self.mem[q as usize].set_rh(p);
let t4 = q as usize;
let t5 = self.cur_tok - ZERO_TOKEN;
self.mem[t4].set_lh(t5);
p = q;
k = k + 1;
}
}
}
for t6 in (1..=k).rev() { kk = t6;
let t7 = (kk - 1) as usize;
let t8 = self.mem[p as usize].lh();
self.dig[t7] = t8;
q = p;
p = self.mem[p as usize].rh();
let t9 = q as usize;
let t10 = self.avail;
self.mem[t9].set_rh(t10);
self.avail = q;
self.dyn_used = self.dyn_used - 1;
}
f = self.round_decimals(k);
if self.cur_cmd != SPACER {
self.back_input();
}
}
}
}
if self.cur_val < 0 {
negative = !negative;
self.cur_val = -self.cur_val;
}
'done_on1: {
'attach_fraction_on1: {
if inf {
if self.scan_keyword(312) {
self.cur_order = FIL;
while self.scan_keyword(108) {
if self.cur_order == FILLL {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(714);
self.print(715);
self.help_ptr = 1;
self.help_line[0] = 716;
self.error();
} else {
self.cur_order = self.cur_order + 1;
}
}
break 'attach_fraction_on1;
}
}
save_cur_val = self.cur_val;
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
'not_found_on1: {
'found_on1: {
if (self.cur_cmd < MIN_INTERNAL) || (self.cur_cmd > MAX_INTERNAL) {
self.back_input();
} else {
if mu {
self.scan_something_internal(MU_VAL, false);
if self.cur_val_level >= GLUE_VAL {
v = self.mem[(self.cur_val + WIDTH_OFFSET) as usize].int();
self.delete_glue_ref(self.cur_val);
self.cur_val = v;
}
if self.cur_val_level != MU_VAL {
self.mu_error();
}
} else {
self.scan_something_internal(DIMEN_VAL, false);
}
v = self.cur_val;
break 'found_on1;
}
if mu {
break 'not_found_on1;
}
if self.scan_keyword(717) {
v = self.font_info[(QUAD_CODE + self.param_base[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
if self.scan_keyword(718) {
v = self.font_info[(X_HEIGHT_CODE + self.param_base[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
break 'not_found_on1;
}
}
self.get_x_token();
if self.cur_cmd != SPACER {
self.back_input();
}
}
self.cur_val = { let t12 = save_cur_val; let t13 = v; let t14 = self.xn_over_d(v, f, 65536); let t15 = 1073741823; self.mult_and_add(t12, t13, t14, t15) };
break 'attach_sign_on1;
}
if mu {
if self.scan_keyword(338) {
break 'attach_fraction_on1;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(714);
self.print(719);
self.help_ptr = 4;
self.help_line[3] = 720;
self.help_line[2] = 721;
self.help_line[1] = 722;
self.help_line[0] = 723;
self.error();
break 'attach_fraction_on1;
}
}
if self.scan_keyword(713) {
self.prepare_mag();
if self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int() != 1000 {
self.cur_val = self.xn_over_d(self.cur_val, 1000, self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int());
f = ((1000 * f) + (65536 * self.remainder)) / self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int();
self.cur_val = self.cur_val + (f / 65536);
f = f % 65536;
}
}
if self.scan_keyword(402) {
break 'attach_fraction_on1;
}
'done2_on1: {
if self.scan_keyword(724) {
num = 7227;
denom = 100;
} else {
if self.scan_keyword(725) {
num = 12;
denom = 1;
} else {
if self.scan_keyword(726) {
num = 7227;
denom = 254;
} else {
if self.scan_keyword(727) {
num = 7227;
denom = 2540;
} else {
if self.scan_keyword(728) {
num = 7227;
denom = 7200;
} else {
if self.scan_keyword(729) {
num = 1238;
denom = 1157;
} else {
if self.scan_keyword(730) {
num = 14856;
denom = 1157;
} else {
if self.scan_keyword(731) {
break 'done_on1;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(714);
self.print(732);
self.help_ptr = 6;
self.help_line[5] = 733;
self.help_line[4] = 734;
self.help_line[3] = 735;
self.help_line[2] = 721;
self.help_line[1] = 722;
self.help_line[0] = 723;
self.error();
break 'done2_on1;
}
}
}
}
}
}
}
}
self.cur_val = self.xn_over_d(self.cur_val, num, denom);
f = ((num * f) + (65536 * self.remainder)) / denom;
self.cur_val = self.cur_val + (f / 65536);
f = f % 65536;
}
}
if self.cur_val >= 16384 {
self.arith_error = true;
} else {
self.cur_val = (self.cur_val * 65536) + f;
}
}
self.get_x_token();
if self.cur_cmd != SPACER {
self.back_input();
}
}
if self.arith_error || (self.cur_val.abs() >= 1073741824) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(736);
self.help_ptr = 2;
self.help_line[1] = 737;
self.help_line[0] = 738;
self.error();
self.cur_val = 1073741823;
self.arith_error = false;
}
if negative {
self.cur_val = -self.cur_val;
}
}

pub fn scan_glue(&mut self, mut level: i32) {
let mut negative: bool = Default::default();
let mut q: i32 = Default::default();
let mut mu: bool = Default::default();
mu = level == MU_VAL;
negative = false;
loop {
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok == (OTHER_TOKEN + 45) {
negative = !negative;
self.cur_tok = OTHER_TOKEN + 43;
}
if self.cur_tok != (OTHER_TOKEN + 43) { break; } }
'exit_on1: {
if (self.cur_cmd >= MIN_INTERNAL) && (self.cur_cmd <= MAX_INTERNAL) {
self.scan_something_internal(level, negative);
if self.cur_val_level >= GLUE_VAL {
if self.cur_val_level != level {
self.mu_error();
}
break 'exit_on1;
}
if self.cur_val_level == INT_VAL {
self.scan_dimen(mu, false, true);
} else {
if level == MU_VAL {
self.mu_error();
}
}
} else {
self.back_input();
self.scan_dimen(mu, false, false);
if negative {
self.cur_val = -self.cur_val;
}
}
q = self.new_spec(self.size.mem_bot);
let t2 = (q + WIDTH_OFFSET) as usize;
let t3 = self.cur_val;
self.mem[t2].set_int(t3);
if self.scan_keyword(739) {
self.scan_dimen(mu, true, false);
let t4 = (q + 2) as usize;
let t5 = self.cur_val;
self.mem[t4].set_int(t5);
let t6 = q as usize;
let t7 = self.cur_order;
self.mem[t6].set_b0(t7);
}
if self.scan_keyword(740) {
self.scan_dimen(mu, true, false);
let t8 = (q + 3) as usize;
let t9 = self.cur_val;
self.mem[t8].set_int(t9);
let t10 = q as usize;
let t11 = self.cur_order;
self.mem[t10].set_b1(t11);
}
self.cur_val = q;
}
}

pub fn add_or_sub(&mut self, mut x: i32, mut y: i32, mut max_answer: i32, mut negative: bool) -> i32 {
let mut result: i32 = Default::default();
let mut a: i32 = Default::default();
if negative {
y = -y;
}
if x >= 0 {
if y <= (max_answer - x) {
a = x + y;
} else {
self.arith_error = true;
a = 0;
}
} else {
if y >= ((-max_answer) - x) {
a = x + y;
} else {
self.arith_error = true;
a = 0;
}
}
result = a;
result }

pub fn quotient(&mut self, mut n: i32, mut d: i32) -> i32 {
let mut result: i32 = Default::default();
let mut negative: bool = Default::default();
let mut a: i32 = Default::default();
if d == 0 {
self.arith_error = true;
a = 0;
} else {
if d > 0 {
negative = false;
} else {
d = -d;
negative = true;
}
if n < 0 {
n = -n;
negative = !negative;
}
a = n / d;
n = n - (a * d);
d = n - d;
if (d + n) >= 0 {
a = a + 1;
}
if negative {
a = -a;
}
}
result = a;
result }

pub fn fract(&mut self, mut x: i32, mut n: i32, mut d: i32, mut max_answer: i32) -> i32 {
let mut result: i32 = Default::default();
let mut negative: bool = Default::default();
let mut a: i32 = Default::default();
let mut f: i32 = Default::default();
let mut h: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
'done_on1: {
'too_big_on1: {
if d == 0 {
break 'too_big_on1;
}
a = 0;
if d > 0 {
negative = false;
} else {
d = -d;
negative = true;
}
if x < 0 {
x = -x;
negative = !negative;
} else {
if x == 0 {
break 'done_on1;
}
}
if n < 0 {
n = -n;
negative = !negative;
}
t = n / d;
if t > (max_answer / x) {
break 'too_big_on1;
}
a = t * x;
n = n - (t * d);
'found_on1: {
if n == 0 {
break 'found_on1;
}
t = x / d;
if t > ((max_answer - a) / n) {
break 'too_big_on1;
}
a = a + (t * n);
x = x - (t * d);
if x == 0 {
break 'found_on1;
}
if x < n {
t = x;
x = n;
n = t;
}
f = 0;
r = (d / 2) - d;
h = -r;
'found1_on1: {
loop {
if (n & 1 != 0) {
r = r + x;
if r >= 0 {
r = r - d;
f = f + 1;
}
}
n = n / 2;
if n == 0 {
break 'found1_on1;
}
if x < h {
x = x + x;
} else {
t = x - d;
x = t + x;
f = f + n;
if x < n {
if x == 0 {
break 'found1_on1;
}
t = x;
x = n;
n = t;
}
}
}
}
if f > (max_answer - a) {
break 'too_big_on1;
}
a = a + f;
}
if negative {
a = -a;
}
break 'done_on1;
}
self.arith_error = true;
a = 0;
}
result = a;
result }

pub fn scan_rule_spec(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.new_rule();
if self.cur_cmd == VRULE {
self.mem[(q + WIDTH_OFFSET) as usize].set_int(DEFAULT_RULE);
} else {
self.mem[(q + HEIGHT_OFFSET) as usize].set_int(DEFAULT_RULE);
self.mem[(q + DEPTH_OFFSET) as usize].set_int(0);
}
'reswitch_again1: loop {
if self.scan_keyword(741) {
self.scan_dimen(false, false, false);
let t5 = (q + WIDTH_OFFSET) as usize;
let t6 = self.cur_val;
self.mem[t5].set_int(t6);
continue 'reswitch_again1;
}
if self.scan_keyword(742) {
self.scan_dimen(false, false, false);
let t7 = (q + HEIGHT_OFFSET) as usize;
let t8 = self.cur_val;
self.mem[t7].set_int(t8);
continue 'reswitch_again1;
}
if self.scan_keyword(743) {
self.scan_dimen(false, false, false);
let t9 = (q + DEPTH_OFFSET) as usize;
let t10 = self.cur_val;
self.mem[t9].set_int(t10);
continue 'reswitch_again1;
}
break; }
result = q;
result }

pub fn str_toks(&mut self, mut b: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut t: i32 = Default::default();
let mut k: i32 = Default::default();
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
p = self.size.mem_top - 3;
self.mem[p as usize].set_rh(0);
k = b;
while k < self.pool_ptr {
t = i32::from(self.str_pool[k as usize]);
if t == 32 {
t = SPACE_TOKEN;
} else {
t = OTHER_TOKEN + t;
}
q = self.avail;
if q == 0 {
q = self.get_avail();
} else {
self.avail = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(0);
self.dyn_used = self.dyn_used + 1;
}
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(t);
p = q;
k = k + 1;
}
self.pool_ptr = b;
result = p;
result }

pub fn the_toks(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut old_setting: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut b: i32 = Default::default();
let mut c: i32 = Default::default();
'exit_on1: {
if (self.cur_chr & 1 != 0) {
c = self.cur_chr;
self.scan_general_text();
if c == 1 {
result = self.cur_val;
} else {
old_setting = self.selector;
self.selector = NEW_STRING;
b = self.pool_ptr;
p = self.get_avail();
let t2 = p as usize;
let t3 = self.mem[(self.size.mem_top - 3) as usize].rh();
self.mem[t2].set_rh(t3);
self.token_show(p);
self.flush_list(p);
self.selector = old_setting;
result = self.str_toks(b);
}
break 'exit_on1;
}
self.get_x_token();
self.scan_something_internal(TOK_VAL, false);
if self.cur_val_level >= IDENT_VAL {
p = self.size.mem_top - 3;
self.mem[p as usize].set_rh(0);
if self.cur_val_level == IDENT_VAL {
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t6 = q as usize;
let t7 = 4095 + self.cur_val;
self.mem[t6].set_lh(t7);
p = q;
} else {
if self.cur_val != 0 {
r = self.mem[self.cur_val as usize].rh();
while r != 0 {
q = self.avail;
if q == 0 {
q = self.get_avail();
} else {
self.avail = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(0);
self.dyn_used = self.dyn_used + 1;
}
self.mem[p as usize].set_rh(q);
let t10 = q as usize;
let t11 = self.mem[r as usize].lh();
self.mem[t10].set_lh(t11);
p = q;
r = self.mem[r as usize].rh();
}
}
}
result = p;
} else {
old_setting = self.selector;
self.selector = NEW_STRING;
b = self.pool_ptr;
match self.cur_val_level {
0 => { // int_val
self.print_int(self.cur_val);
}
1 => { // dimen_val
self.print_scaled(self.cur_val);
self.print(402);
}
2 => { // glue_val
self.print_spec(self.cur_val, 402);
self.delete_glue_ref(self.cur_val);
}
3 => { // mu_val
self.print_spec(self.cur_val, 338);
self.delete_glue_ref(self.cur_val);
}
_ => {
}
}
self.selector = old_setting;
result = self.str_toks(b);
}
}
result }

pub fn scan_toks(&mut self, mut macro_def: bool, mut xpand: bool) -> i32 {
let mut result: i32 = Default::default();
let mut t: i32 = Default::default();
let mut s: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut unbalance: i32 = Default::default();
let mut hash_brace: i32 = Default::default();
if macro_def {
self.scanner_status = DEFINING;
} else {
self.scanner_status = ABSORBING;
}
self.warning_index = self.cur_cs;
self.def_ref = self.get_avail();
let t2 = self.def_ref as usize;
self.mem[t2].set_lh(0);
p = self.def_ref;
hash_brace = 0;
t = ZERO_TOKEN;
'found_on1: {
if macro_def {
'done_on3: {
'done1_on3: {
loop {
'continue_again4: loop {
self.get_token();
if self.cur_tok < RIGHT_BRACE_LIMIT {
break 'done1_on3;
}
if self.cur_cmd == MAC_PARAM {
s = MATCH_TOKEN + self.cur_chr;
self.get_token();
if self.cur_tok < LEFT_BRACE_LIMIT {
hash_brace = self.cur_tok;
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t6 = q as usize;
let t7 = self.cur_tok;
self.mem[t6].set_lh(t7);
p = q;
q = self.get_avail();
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(END_MATCH_TOKEN);
p = q;
break 'done_on3;
}
if t == (ZERO_TOKEN + 9) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(754);
self.help_ptr = 2;
self.help_line[1] = 755;
self.help_line[0] = 756;
self.error();
continue 'continue_again4;
} else {
t = t + 1;
if self.cur_tok != t {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(757);
self.help_ptr = 2;
self.help_line[1] = 758;
self.help_line[0] = 759;
self.back_error();
}
self.cur_tok = s;
}
}
break; }
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t15 = q as usize;
let t16 = self.cur_tok;
self.mem[t15].set_lh(t16);
p = q;
}
}
q = self.get_avail();
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(END_MATCH_TOKEN);
p = q;
if self.cur_cmd == RIGHT_BRACE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(666);
self.align_state = self.align_state + 1;
self.help_ptr = 2;
self.help_line[1] = 752;
self.help_line[0] = 753;
self.error();
break 'found_on1;
}
}
} else {
self.scan_left_brace();
}
unbalance = 1;
loop {
if xpand {
'done2_on21: {
loop {
self.get_next();
if self.cur_cmd >= CALL {
if self.mem[self.mem[self.cur_chr as usize].rh() as usize].lh() == PROTECTED_TOKEN {
self.cur_cmd = RELAX;
self.cur_chr = NO_EXPAND_FLAG;
}
}
if self.cur_cmd <= MAX_COMMAND {
break 'done2_on21;
}
if self.cur_cmd != THE {
self.expand();
} else {
q = self.the_toks();
if self.mem[(self.size.mem_top - 3) as usize].rh() != 0 {
let t22 = p as usize;
let t23 = self.mem[(self.size.mem_top - 3) as usize].rh();
self.mem[t22].set_rh(t23);
p = q;
}
}
}
}
self.x_token();
} else {
self.get_token();
}
if self.cur_tok < RIGHT_BRACE_LIMIT {
if self.cur_cmd < RIGHT_BRACE {
unbalance = unbalance + 1;
} else {
unbalance = unbalance - 1;
if unbalance == 0 {
break 'found_on1;
}
}
} else {
if self.cur_cmd == MAC_PARAM {
if macro_def {
s = self.cur_tok;
if xpand {
self.get_x_token();
} else {
self.get_token();
}
if self.cur_cmd != MAC_PARAM {
if (self.cur_tok <= ZERO_TOKEN) || (self.cur_tok > t) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(760);
self.sprint_cs(self.warning_index);
self.help_ptr = 3;
self.help_line[2] = 761;
self.help_line[1] = 762;
self.help_line[0] = 763;
self.back_error();
self.cur_tok = s;
} else {
self.cur_tok = (OUT_PARAM_TOKEN - 48) + self.cur_chr;
}
}
}
}
}
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t28 = q as usize;
let t29 = self.cur_tok;
self.mem[t28].set_lh(t29);
p = q;
}
}
self.scanner_status = NORMAL;
if hash_brace != 0 {
q = self.get_avail();
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(hash_brace);
p = q;
}
result = p;
result }

pub fn read_toks(&mut self, mut n: i32, mut r: i32, mut j: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
let mut m: i32 = Default::default();
self.scanner_status = DEFINING;
self.warning_index = r;
self.def_ref = self.get_avail();
let t1 = self.def_ref as usize;
self.mem[t1].set_lh(0);
p = self.def_ref;
q = self.get_avail();
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(END_MATCH_TOKEN);
p = q;
if (n < 0) || (n > 15) {
m = 16;
} else {
m = n;
}
s = self.align_state;
self.align_state = 1000000;
loop {
self.begin_file_reading();
self.cur_input.name_field = m + 1;
if self.read_open[m as usize] == CLOSED {
if self.interaction > NONSTOP_MODE {
if n < 0 {
self.print(339);
self.term_input();
} else {
self.print_ln();
self.sprint_cs(r);
self.print(61);
self.term_input();
n = -1;
}
} else {
self.fatal_error(764);
}
} else {
if self.read_open[m as usize] == JUST_OPEN {
if self.input_ln(Stream::ReadFile(m), false) {
self.read_open[m as usize] = NORMAL;
} else {
self.a_close(Stream::ReadFile(m));
self.read_open[m as usize] = CLOSED;
}
} else {
if !self.input_ln(Stream::ReadFile(m), true) {
self.a_close(Stream::ReadFile(m));
self.read_open[m as usize] = CLOSED;
if self.align_state != 1000000 {
self.runaway();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(765);
self.print_esc(538);
self.help_ptr = 1;
self.help_line[0] = 766;
self.align_state = 1000000;
self.cur_input.limit_field = 0;
self.error();
}
}
}
}
self.cur_input.limit_field = self.last;
if (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() < 0) || (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() > 255) {
self.cur_input.limit_field = self.cur_input.limit_field - 1;
} else {
let t9 = self.cur_input.limit_field as usize;
let t10 = (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int()) as u8;
self.buffer[t9] = t10;
}
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
self.cur_input.state_field = NEW_LINE;
'done_on4: {
if j == 1 {
while self.cur_input.loc_field <= self.cur_input.limit_field {
self.cur_chr = i32::from(self.buffer[self.cur_input.loc_field as usize]);
self.cur_input.loc_field = self.cur_input.loc_field + 1;
if self.cur_chr == 32 {
self.cur_tok = SPACE_TOKEN;
} else {
self.cur_tok = self.cur_chr + OTHER_TOKEN;
}
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t12 = q as usize;
let t13 = self.cur_tok;
self.mem[t12].set_lh(t13);
p = q;
}
break 'done_on4;
}
loop {
self.get_token();
if self.cur_tok == 0 {
break 'done_on4;
}
if self.align_state < 1000000 {
loop {
self.get_token();
if self.cur_tok == 0 { break; } }
self.align_state = 1000000;
break 'done_on4;
}
q = self.get_avail();
self.mem[p as usize].set_rh(q);
let t15 = q as usize;
let t16 = self.cur_tok;
self.mem[t15].set_lh(t16);
p = q;
}
}
self.end_file_reading();
if self.align_state == 1000000 { break; } }
self.cur_val = self.def_ref;
self.scanner_status = NORMAL;
self.align_state = s;
}

pub fn change_if_limit(&mut self, mut l: i32, mut p: i32) {
let mut q: i32 = Default::default();
'exit_on1: {
if p == self.cond_ptr {
self.if_limit = l;
} else {
q = self.cond_ptr;
loop {
if q == 0 {
self.confusion(767);
}
if self.mem[q as usize].rh() == p {
self.mem[q as usize].set_b0(l);
break 'exit_on1;
}
q = self.mem[q as usize].rh();
}
}
}
}

pub fn begin_name(&mut self) {
self.area_delimiter = 0;
self.ext_delimiter = 0;
}

pub fn more_name(&mut self, mut c: i32) -> bool {
let mut result: bool = Default::default();
if c == 32 {
result = false;
} else {
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
let t1 = self.pool_ptr as usize;
let t2 = (c) as u8;
self.str_pool[t1] = t2;
self.pool_ptr = self.pool_ptr + 1;
if (c == 62) || (c == 58) {
self.area_delimiter = self.pool_ptr - self.str_start[self.str_ptr as usize];
self.ext_delimiter = 0;
} else {
if (c == 46) && (self.ext_delimiter == 0) {
self.ext_delimiter = self.pool_ptr - self.str_start[self.str_ptr as usize];
}
}
result = true;
}
result }

pub fn end_name(&mut self) {
if (self.str_ptr + 3) > self.size.max_strings {
self.overflow(259, self.size.max_strings - self.init_str_ptr);
}
if self.area_delimiter == 0 {
self.cur_area = 339;
} else {
self.cur_area = self.str_ptr;
let t1 = (self.str_ptr + 1) as usize;
let t2 = self.str_start[self.str_ptr as usize] + self.area_delimiter;
self.str_start[t1] = t2;
self.str_ptr = self.str_ptr + 1;
}
if self.ext_delimiter == 0 {
self.cur_ext = 339;
self.cur_name = self.make_string();
} else {
self.cur_name = self.str_ptr;
let t3 = (self.str_ptr + 1) as usize;
let t4 = ((self.str_start[self.str_ptr as usize] + self.ext_delimiter) - self.area_delimiter) - 1;
self.str_start[t3] = t4;
self.str_ptr = self.str_ptr + 1;
self.cur_ext = self.make_string();
}
}

pub fn pack_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
let mut k: i32 = Default::default();
let mut c: i32 = Default::default();
let mut j: i32 = Default::default();
k = 0;
for t1 in self.str_start[a as usize]..=self.str_start[(a + 1) as usize] - 1 { j = t1;
c = i32::from(self.str_pool[j as usize]);
k = k + 1;
if k <= FILE_NAME_SIZE {
let t2 = (k - 1) as usize;
let t3 = self.xchr[c as usize];
self.name_of_file[t2] = t3;
}
}
for t4 in self.str_start[n as usize]..=self.str_start[(n + 1) as usize] - 1 { j = t4;
c = i32::from(self.str_pool[j as usize]);
k = k + 1;
if k <= FILE_NAME_SIZE {
let t5 = (k - 1) as usize;
let t6 = self.xchr[c as usize];
self.name_of_file[t5] = t6;
}
}
for t7 in self.str_start[e as usize]..=self.str_start[(e + 1) as usize] - 1 { j = t7;
c = i32::from(self.str_pool[j as usize]);
k = k + 1;
if k <= FILE_NAME_SIZE {
let t8 = (k - 1) as usize;
let t9 = self.xchr[c as usize];
self.name_of_file[t8] = t9;
}
}
if k <= FILE_NAME_SIZE {
self.name_length = k;
} else {
self.name_length = FILE_NAME_SIZE;
}
for t10 in self.name_length + 1..=FILE_NAME_SIZE { k = t10;
self.name_of_file[(k - 1) as usize] = 32;
}
}

pub fn pack_buffered_name(&mut self, mut n: i32, mut a: i32, mut b: i32) {
let mut k: i32 = Default::default();
let mut c: i32 = Default::default();
let mut j: i32 = Default::default();
if ((((n + b) - a) + 1) + FORMAT_EXT_LENGTH) > FILE_NAME_SIZE {
b = (((a + FILE_NAME_SIZE) - n) - 1) - FORMAT_EXT_LENGTH;
}
k = 0;
for t1 in 1..=n { j = t1;
c = i32::from(self.xord[usize::from(self.tex_format_default[(j - 1) as usize])]);
k = k + 1;
if k <= FILE_NAME_SIZE {
let t2 = (k - 1) as usize;
let t3 = self.xchr[c as usize];
self.name_of_file[t2] = t3;
}
}
for t4 in a..=b { j = t4;
c = i32::from(self.buffer[j as usize]);
k = k + 1;
if k <= FILE_NAME_SIZE {
let t5 = (k - 1) as usize;
let t6 = self.xchr[c as usize];
self.name_of_file[t5] = t6;
}
}
for t7 in (FORMAT_DEFAULT_LENGTH - FORMAT_EXT_LENGTH) + 1..=FORMAT_DEFAULT_LENGTH { j = t7;
c = i32::from(self.xord[usize::from(self.tex_format_default[(j - 1) as usize])]);
k = k + 1;
if k <= FILE_NAME_SIZE {
let t8 = (k - 1) as usize;
let t9 = self.xchr[c as usize];
self.name_of_file[t8] = t9;
}
}
if k <= FILE_NAME_SIZE {
self.name_length = k;
} else {
self.name_length = FILE_NAME_SIZE;
}
for t10 in self.name_length + 1..=FILE_NAME_SIZE { k = t10;
self.name_of_file[(k - 1) as usize] = 32;
}
}

pub fn make_name_string(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut k: i32 = Default::default();
if (((self.pool_ptr + self.name_length) > self.size.pool_size) || (self.str_ptr == self.size.max_strings)) || ((self.pool_ptr - self.str_start[self.str_ptr as usize]) > 0) {
result = 63;
} else {
for t1 in 1..=self.name_length { k = t1;
let t2 = self.pool_ptr as usize;
let t3 = self.xord[usize::from(self.name_of_file[(k - 1) as usize])];
self.str_pool[t2] = t3;
self.pool_ptr = self.pool_ptr + 1;
}
result = self.make_string();
}
result }

pub fn a_make_name_string(&mut self, mut f: Stream) -> i32 {
let mut result: i32 = Default::default();
if self.ltx_on {
result = self.ltx_found_name();
} else {
result = self.make_name_string();
}
result }

pub fn b_make_name_string(&mut self, mut f: Stream) -> i32 {
let mut result: i32 = Default::default();
result = self.make_name_string();
result }

pub fn w_make_name_string(&mut self, mut f: Stream) -> i32 {
let mut result: i32 = Default::default();
result = self.make_name_string();
result }

pub fn scan_file_name(&mut self) {
'exit_on1: {
if self.ltx_on {
self.ltx_scan_file_name();
break 'exit_on1;
}
self.name_in_progress = true;
self.begin_name();
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
'done_on1: {
loop {
if (self.cur_cmd > OTHER_CHAR) || (self.cur_chr > 255) {
self.back_input();
break 'done_on1;
}
if !self.more_name(self.cur_chr) {
break 'done_on1;
}
self.get_x_token();
}
}
self.end_name();
self.name_in_progress = false;
}
}

pub fn pack_job_name(&mut self, mut s: i32) {
self.cur_area = 339;
self.cur_ext = s;
self.cur_name = self.job_name;
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
}

pub fn prompt_file_name(&mut self, mut s: i32, mut e: i32) {
let mut k: i32 = Default::default();
if self.interaction == SCROLL_MODE {
}
if s == 798 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(799);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(800);
}
self.print_file_name(self.cur_name, self.cur_area, self.cur_ext);
self.print(801);
if e == 802 {
self.show_context();
}
self.print_nl(803);
self.print(s);
if self.interaction < SCROLL_MODE {
self.fatal_error(804);
}
self.print(575);
self.term_input();
self.begin_name();
k = self.first;
while (i32::from(self.buffer[k as usize]) == 32) && (k < self.last) {
k = k + 1;
}
'done_on1: {
loop {
if k == self.last {
break 'done_on1;
}
if !self.more_name(i32::from(self.buffer[k as usize])) {
break 'done_on1;
}
k = k + 1;
}
}
self.end_name();
if self.cur_ext == 339 {
self.cur_ext = e;
}
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
}

pub fn read_font_info(&mut self, mut u: i32, mut nom: i32, mut aire: i32, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut k: i32 = Default::default();
let mut file_opened: bool = Default::default();
let mut lf: i32 = Default::default();
let mut lh: i32 = Default::default();
let mut bc: i32 = Default::default();
let mut ec: i32 = Default::default();
let mut nw: i32 = Default::default();
let mut nh: i32 = Default::default();
let mut nd: i32 = Default::default();
let mut ni: i32 = Default::default();
let mut nl: i32 = Default::default();
let mut nk: i32 = Default::default();
let mut ne: i32 = Default::default();
let mut np: i32 = Default::default();
let mut f: i32 = Default::default();
let mut g: i32 = Default::default();
let mut a: i32 = Default::default();
let mut b: i32 = Default::default();
let mut c: i32 = Default::default();
let mut d: i32 = Default::default();
let mut qw: Word = Default::default();
let mut sw: i32 = Default::default();
let mut bch_label: i32 = Default::default();
let mut bchar: i32 = Default::default();
let mut z: i32 = Default::default();
let mut alpha: i32 = Default::default();
let mut beta: i32 = Default::default();
g = FONT_BASE;
file_opened = false;
if aire == 339 {
self.pack_file_name(nom, 796, 822);
} else {
self.pack_file_name(nom, aire, 822);
}
'done_on1: {
'bad_tfm_on1: {
if !self.b_open_in(Stream::TfmFile) {
break 'bad_tfm_on1;
}
file_opened = true;
lf = self.host.tfm_file.byte();
if lf > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
lf = (lf * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
lh = self.host.tfm_file.byte();
if lh > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
lh = (lh * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
bc = self.host.tfm_file.byte();
if bc > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
bc = (bc * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
ec = self.host.tfm_file.byte();
if ec > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
ec = (ec * 256) + self.host.tfm_file.byte();
if (bc > (ec + 1)) || (ec > 255) {
break 'bad_tfm_on1;
}
if bc > 255 {
bc = 1;
ec = 0;
}
self.host.tfm_file.get();
nw = self.host.tfm_file.byte();
if nw > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
nw = (nw * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
nh = self.host.tfm_file.byte();
if nh > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
nh = (nh * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
nd = self.host.tfm_file.byte();
if nd > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
nd = (nd * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
ni = self.host.tfm_file.byte();
if ni > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
ni = (ni * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
nl = self.host.tfm_file.byte();
if nl > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
nl = (nl * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
nk = self.host.tfm_file.byte();
if nk > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
nk = (nk * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
ne = self.host.tfm_file.byte();
if ne > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
ne = (ne * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
np = self.host.tfm_file.byte();
if np > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
np = (np * 256) + self.host.tfm_file.byte();
if lf != ((((((((((6 + lh) + ((ec - bc) + 1)) + nw) + nh) + nd) + ni) + nl) + nk) + ne) + np) {
break 'bad_tfm_on1;
}
if (((nw == 0) || (nh == 0)) || (nd == 0)) || (ni == 0) {
break 'bad_tfm_on1;
}
lf = (lf - 6) - lh;
if np < 7 {
lf = (lf + 7) - np;
}
if (self.font_ptr == self.size.font_max) || ((self.fmem_ptr + lf) > self.size.font_mem_size) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(813);
self.sprint_cs(u);
self.print_char(61);
self.print_file_name(nom, aire, 339);
if s >= 0 {
self.print(751);
self.print_scaled(s);
self.print(402);
} else {
if s != (-1000) {
self.print(814);
self.print_int(-s);
}
}
self.print(823);
self.help_ptr = 4;
self.help_line[3] = 824;
self.help_line[2] = 825;
self.help_line[1] = 826;
self.help_line[0] = 827;
self.error();
break 'done_on1;
}
f = self.font_ptr + 1;
let t6 = (f - FONT_BASE) as usize;
let t7 = self.fmem_ptr - bc;
self.char_base[t6] = t7;
let t8 = (f - FONT_BASE) as usize;
let t9 = (self.char_base[(f - FONT_BASE) as usize] + ec) + 1;
self.width_base[t8] = t9;
let t10 = (f - FONT_BASE) as usize;
let t11 = self.width_base[(f - FONT_BASE) as usize] + nw;
self.height_base[t10] = t11;
let t12 = (f - FONT_BASE) as usize;
let t13 = self.height_base[(f - FONT_BASE) as usize] + nh;
self.depth_base[t12] = t13;
let t14 = (f - FONT_BASE) as usize;
let t15 = self.depth_base[(f - FONT_BASE) as usize] + nd;
self.italic_base[t14] = t15;
let t16 = (f - FONT_BASE) as usize;
let t17 = self.italic_base[(f - FONT_BASE) as usize] + ni;
self.lig_kern_base[t16] = t17;
let t18 = (f - FONT_BASE) as usize;
let t19 = (self.lig_kern_base[(f - FONT_BASE) as usize] + nl) - (256 * (128 + MIN_QUARTERWORD));
self.kern_base[t18] = t19;
let t20 = (f - FONT_BASE) as usize;
let t21 = (self.kern_base[(f - FONT_BASE) as usize] + (256 * (128 + MIN_QUARTERWORD))) + nk;
self.exten_base[t20] = t21;
let t22 = (f - FONT_BASE) as usize;
let t23 = self.exten_base[(f - FONT_BASE) as usize] + ne;
self.param_base[t22] = t23;
if lh < 2 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
qw.set_b0(a + MIN_QUARTERWORD);
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
qw.set_b1(b + MIN_QUARTERWORD);
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
qw.set_b2(c + MIN_QUARTERWORD);
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
qw.set_b3(d + MIN_QUARTERWORD);
let t24 = (f - FONT_BASE) as usize;
self.font_check[t24] = qw;
self.host.tfm_file.get();
z = self.host.tfm_file.byte();
if z > 127 {
break 'bad_tfm_on1;
}
self.host.tfm_file.get();
z = (z * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
z = (z * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
z = (z * 16) + (self.host.tfm_file.byte() / 16);
if z < 65536 {
break 'bad_tfm_on1;
}
while lh > 2 {
self.host.tfm_file.get();
self.host.tfm_file.get();
self.host.tfm_file.get();
self.host.tfm_file.get();
lh = lh - 1;
}
let t25 = (f - FONT_BASE) as usize;
self.font_dsize[t25] = z;
if s != (-1000) {
if s >= 0 {
z = s;
} else {
z = self.xn_over_d(z, -s, 1000);
}
}
let t26 = (f - FONT_BASE) as usize;
self.font_size[t26] = z;
for t27 in self.fmem_ptr..=self.width_base[(f - FONT_BASE) as usize] - 1 { k = t27;
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
qw.set_b0(a + MIN_QUARTERWORD);
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
qw.set_b1(b + MIN_QUARTERWORD);
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
qw.set_b2(c + MIN_QUARTERWORD);
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
qw.set_b3(d + MIN_QUARTERWORD);
self.font_info[k as usize] = qw;
if (((a >= nw) || ((b / 16) >= nh)) || ((b % 16) >= nd)) || ((c / 4) >= ni) {
break 'bad_tfm_on1;
}
match c % 4 {
1 => { // lig_tag
if d >= nl {
break 'bad_tfm_on1;
}
}
3 => { // ext_tag
if d >= ne {
break 'bad_tfm_on1;
}
}
2 => { // list_tag
if (d < bc) || (d > ec) {
break 'bad_tfm_on1;
}
'not_found_on29: {
while d < ((k + bc) - self.fmem_ptr) {
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + d) as usize];
if ((qw.b2() - MIN_QUARTERWORD) % 4) != LIST_TAG {
break 'not_found_on29;
}
d = qw.b3() - MIN_QUARTERWORD;
}
if d == ((k + bc) - self.fmem_ptr) {
break 'bad_tfm_on1;
}
}
}
_ => {
}
}
}
alpha = 16;
while z >= 8388608 {
z = z / 2;
alpha = alpha + alpha;
}
beta = 256 / alpha;
alpha = alpha * z;
for t30 in self.width_base[(f - FONT_BASE) as usize]..=self.lig_kern_base[(f - FONT_BASE) as usize] - 1 { k = t30;
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
sw = (((((d * z) / 256) + (c * z)) / 256) + (b * z)) / beta;
if a == 0 {
self.font_info[k as usize].set_int(sw);
} else {
if a == 255 {
self.font_info[k as usize].set_int(sw - alpha);
} else {
break 'bad_tfm_on1;
}
}
}
if self.font_info[self.width_base[(f - FONT_BASE) as usize] as usize].int() != 0 {
break 'bad_tfm_on1;
}
if self.font_info[self.height_base[(f - FONT_BASE) as usize] as usize].int() != 0 {
break 'bad_tfm_on1;
}
if self.font_info[self.depth_base[(f - FONT_BASE) as usize] as usize].int() != 0 {
break 'bad_tfm_on1;
}
if self.font_info[self.italic_base[(f - FONT_BASE) as usize] as usize].int() != 0 {
break 'bad_tfm_on1;
}
bch_label = 32767;
bchar = 256;
if nl > 0 {
for t33 in self.lig_kern_base[(f - FONT_BASE) as usize]..=(self.kern_base[(f - FONT_BASE) as usize] + (256 * (128 + MIN_QUARTERWORD))) - 1 { k = t33;
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
qw.set_b0(a + MIN_QUARTERWORD);
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
qw.set_b1(b + MIN_QUARTERWORD);
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
qw.set_b2(c + MIN_QUARTERWORD);
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
qw.set_b3(d + MIN_QUARTERWORD);
self.font_info[k as usize] = qw;
if a > 128 {
if ((256 * c) + d) >= nl {
break 'bad_tfm_on1;
}
if a == 255 {
if k == self.lig_kern_base[(f - FONT_BASE) as usize] {
bchar = b;
}
}
} else {
if b != bchar {
if (b < bc) || (b > ec) {
break 'bad_tfm_on1;
}
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + b) as usize];
if !(qw.b0() > MIN_QUARTERWORD) {
break 'bad_tfm_on1;
}
}
if c < 128 {
if (d < bc) || (d > ec) {
break 'bad_tfm_on1;
}
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + d) as usize];
if !(qw.b0() > MIN_QUARTERWORD) {
break 'bad_tfm_on1;
}
} else {
if ((256 * (c - 128)) + d) >= nk {
break 'bad_tfm_on1;
}
}
if a < 128 {
if (((k - self.lig_kern_base[(f - FONT_BASE) as usize]) + a) + 1) >= nl {
break 'bad_tfm_on1;
}
}
}
}
if a == 255 {
bch_label = (256 * c) + d;
}
}
for t35 in self.kern_base[(f - FONT_BASE) as usize] + (256 * (128 + MIN_QUARTERWORD))..=self.exten_base[(f - FONT_BASE) as usize] - 1 { k = t35;
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
sw = (((((d * z) / 256) + (c * z)) / 256) + (b * z)) / beta;
if a == 0 {
self.font_info[k as usize].set_int(sw);
} else {
if a == 255 {
self.font_info[k as usize].set_int(sw - alpha);
} else {
break 'bad_tfm_on1;
}
}
}
for t38 in self.exten_base[(f - FONT_BASE) as usize]..=self.param_base[(f - FONT_BASE) as usize] - 1 { k = t38;
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
qw.set_b0(a + MIN_QUARTERWORD);
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
qw.set_b1(b + MIN_QUARTERWORD);
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
qw.set_b2(c + MIN_QUARTERWORD);
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
qw.set_b3(d + MIN_QUARTERWORD);
self.font_info[k as usize] = qw;
if a != 0 {
if (a < bc) || (a > ec) {
break 'bad_tfm_on1;
}
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + a) as usize];
if !(qw.b0() > MIN_QUARTERWORD) {
break 'bad_tfm_on1;
}
}
if b != 0 {
if (b < bc) || (b > ec) {
break 'bad_tfm_on1;
}
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + b) as usize];
if !(qw.b0() > MIN_QUARTERWORD) {
break 'bad_tfm_on1;
}
}
if c != 0 {
if (c < bc) || (c > ec) {
break 'bad_tfm_on1;
}
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + c) as usize];
if !(qw.b0() > MIN_QUARTERWORD) {
break 'bad_tfm_on1;
}
}
if (d < bc) || (d > ec) {
break 'bad_tfm_on1;
}
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + d) as usize];
if !(qw.b0() > MIN_QUARTERWORD) {
break 'bad_tfm_on1;
}
}
for t40 in 1..=np { k = t40;
if k == 1 {
self.host.tfm_file.get();
sw = self.host.tfm_file.byte();
if sw > 127 {
sw = sw - 256;
}
self.host.tfm_file.get();
sw = (sw * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
sw = (sw * 256) + self.host.tfm_file.byte();
self.host.tfm_file.get();
let t41 = self.param_base[(f - FONT_BASE) as usize] as usize;
let t42 = (sw * 16) + (self.host.tfm_file.byte() / 16);
self.font_info[t41].set_int(t42);
} else {
self.host.tfm_file.get();
a = self.host.tfm_file.byte();
self.host.tfm_file.get();
b = self.host.tfm_file.byte();
self.host.tfm_file.get();
c = self.host.tfm_file.byte();
self.host.tfm_file.get();
d = self.host.tfm_file.byte();
sw = (((((d * z) / 256) + (c * z)) / 256) + (b * z)) / beta;
if a == 0 {
let t43 = ((self.param_base[(f - FONT_BASE) as usize] + k) - 1) as usize;
self.font_info[t43].set_int(sw);
} else {
if a == 255 {
let t44 = ((self.param_base[(f - FONT_BASE) as usize] + k) - 1) as usize;
let t45 = sw - alpha;
self.font_info[t44].set_int(t45);
} else {
break 'bad_tfm_on1;
}
}
}
}
if self.host.tfm_file.eof() {
break 'bad_tfm_on1;
}
for t46 in np + 1..=7 { k = t46;
let t47 = ((self.param_base[(f - FONT_BASE) as usize] + k) - 1) as usize;
self.font_info[t47].set_int(0);
}
if np >= 7 {
let t48 = (f - FONT_BASE) as usize;
self.font_params[t48] = np;
} else {
let t49 = (f - FONT_BASE) as usize;
self.font_params[t49] = 7;
}
let t50 = (f - FONT_BASE) as usize;
let t51 = self.eqtb[(INT_BASE + DEFAULT_HYPHEN_CHAR_CODE - ACTIVE_BASE) as usize].int();
self.hyphen_char[t50] = t51;
let t52 = (f - FONT_BASE) as usize;
let t53 = self.eqtb[(INT_BASE + DEFAULT_SKEW_CHAR_CODE - ACTIVE_BASE) as usize].int();
self.skew_char[t52] = t53;
if bch_label < nl {
let t54 = (f - FONT_BASE) as usize;
let t55 = bch_label + self.lig_kern_base[(f - FONT_BASE) as usize];
self.bchar_label[t54] = t55;
} else {
let t56 = (f - FONT_BASE) as usize;
self.bchar_label[t56] = NON_ADDRESS;
}
let t57 = (f - FONT_BASE) as usize;
let t58 = bchar + MIN_QUARTERWORD;
self.font_bchar[t57] = t58;
let t59 = (f - FONT_BASE) as usize;
let t60 = bchar + MIN_QUARTERWORD;
self.font_false_bchar[t59] = t60;
if bchar <= ec {
if bchar >= bc {
qw = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + bchar) as usize];
if qw.b0() > MIN_QUARTERWORD {
let t61 = (f - FONT_BASE) as usize;
let t62 = 256 + MIN_QUARTERWORD;
self.font_false_bchar[t61] = t62;
}
}
}
let t63 = (f - FONT_BASE) as usize;
self.font_name[t63] = nom;
let t64 = (f - FONT_BASE) as usize;
self.font_area[t64] = aire;
let t65 = (f - FONT_BASE) as usize;
let t66 = (bc) as u8;
self.font_bc[t65] = t66;
let t67 = (f - FONT_BASE) as usize;
let t68 = (ec) as u8;
self.font_ec[t67] = t68;
let t69 = (f - FONT_BASE) as usize;
self.font_glue[t69] = 0;
let t70 = (f - FONT_BASE) as usize;
let t71 = self.char_base[(f - FONT_BASE) as usize] - MIN_QUARTERWORD;
self.char_base[t70] = t71;
let t72 = (f - FONT_BASE) as usize;
let t73 = self.width_base[(f - FONT_BASE) as usize] - MIN_QUARTERWORD;
self.width_base[t72] = t73;
let t74 = (f - FONT_BASE) as usize;
let t75 = self.lig_kern_base[(f - FONT_BASE) as usize] - MIN_QUARTERWORD;
self.lig_kern_base[t74] = t75;
let t76 = (f - FONT_BASE) as usize;
let t77 = self.kern_base[(f - FONT_BASE) as usize] - MIN_QUARTERWORD;
self.kern_base[t76] = t77;
let t78 = (f - FONT_BASE) as usize;
let t79 = self.exten_base[(f - FONT_BASE) as usize] - MIN_QUARTERWORD;
self.exten_base[t78] = t79;
let t80 = (f - FONT_BASE) as usize;
let t81 = self.param_base[(f - FONT_BASE) as usize] - 1;
self.param_base[t80] = t81;
self.fmem_ptr = self.fmem_ptr + lf;
self.font_ptr = f;
g = f;
break 'done_on1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(813);
self.sprint_cs(u);
self.print_char(61);
self.print_file_name(nom, aire, 339);
if s >= 0 {
self.print(751);
self.print_scaled(s);
self.print(402);
} else {
if s != (-1000) {
self.print(814);
self.print_int(-s);
}
}
if file_opened {
self.print(815);
} else {
self.print(816);
}
self.help_ptr = 5;
self.help_line[4] = 817;
self.help_line[3] = 818;
self.help_line[2] = 819;
self.help_line[1] = 820;
self.help_line[0] = 821;
self.error();
}
if file_opened {
self.b_close(Stream::TfmFile);
}
result = g;
result }

pub fn char_warning(&mut self, mut f: i32, mut c: i32) {
let mut old_setting: i32 = Default::default();
if self.eqtb[(INT_BASE + TRACING_LOST_CHARS_CODE - ACTIVE_BASE) as usize].int() > 0 {
old_setting = self.eqtb[(INT_BASE + TRACING_ONLINE_CODE - ACTIVE_BASE) as usize].int();
if (self.etex_mode == 1) && (self.eqtb[(INT_BASE + TRACING_LOST_CHARS_CODE - ACTIVE_BASE) as usize].int() > 1) {
self.eqtb[(INT_BASE + TRACING_ONLINE_CODE - ACTIVE_BASE) as usize].set_int(1);
}
self.begin_diagnostic();
self.print_nl(836);
self.print(c);
self.print(837);
self.slow_print(self.font_name[(f - FONT_BASE) as usize]);
self.print_char(33);
self.end_diagnostic(false);
let t2 = (INT_BASE + TRACING_ONLINE_CODE - ACTIVE_BASE) as usize;
self.eqtb[t2].set_int(old_setting);
}
}

pub fn new_character(&mut self, mut f: i32, mut c: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
'exit_on1: {
if i32::from(self.font_bc[(f - FONT_BASE) as usize]) <= c {
if i32::from(self.font_ec[(f - FONT_BASE) as usize]) >= c {
if self.font_info[((self.char_base[(f - FONT_BASE) as usize] + c) + MIN_QUARTERWORD) as usize].b0() > MIN_QUARTERWORD {
p = self.get_avail();
let t2 = p as usize;
self.mem[t2].set_b0(f);
let t3 = p as usize;
let t4 = c + MIN_QUARTERWORD;
self.mem[t3].set_b1(t4);
result = p;
break 'exit_on1;
}
}
}
self.char_warning(f, c);
result = 0;
}
result }

pub fn dvi_swap(&mut self) {
if self.dvi_limit == self.size.dvi_buf_size {
self.write_dvi(0, self.half_buf - 1);
self.dvi_limit = self.half_buf;
self.dvi_offset = self.dvi_offset + self.size.dvi_buf_size;
self.dvi_ptr = 0;
} else {
self.write_dvi(self.half_buf, self.size.dvi_buf_size - 1);
self.dvi_limit = self.size.dvi_buf_size;
}
self.dvi_gone = self.dvi_gone + self.half_buf;
}

pub fn dvi_four(&mut self, mut x: i32) {
if x >= 0 {
let t1 = self.dvi_ptr as usize;
let t2 = (x / 16777216) as u8;
self.dvi_buf[t1] = t2;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
} else {
x = x + 1073741824;
x = x + 1073741824;
let t3 = self.dvi_ptr as usize;
let t4 = ((x / 16777216) + 128) as u8;
self.dvi_buf[t3] = t4;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
x = x % 16777216;
let t5 = self.dvi_ptr as usize;
let t6 = (x / 65536) as u8;
self.dvi_buf[t5] = t6;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
x = x % 65536;
let t7 = self.dvi_ptr as usize;
let t8 = (x / 256) as u8;
self.dvi_buf[t7] = t8;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t9 = self.dvi_ptr as usize;
let t10 = (x % 256) as u8;
self.dvi_buf[t9] = t10;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}

pub fn dvi_pop(&mut self, mut l: i32) {
if (l == (self.dvi_offset + self.dvi_ptr)) && (self.dvi_ptr > 0) {
self.dvi_ptr = self.dvi_ptr - 1;
} else {
let t1 = self.dvi_ptr as usize;
let t2 = (POP) as u8;
self.dvi_buf[t1] = t2;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
}

pub fn dvi_font_def(&mut self, mut f: i32) {
let mut k: i32 = Default::default();
let t1 = self.dvi_ptr as usize;
let t2 = (FNT_DEF1) as u8;
self.dvi_buf[t1] = t2;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t3 = self.dvi_ptr as usize;
let t4 = ((f - FONT_BASE) - 1) as u8;
self.dvi_buf[t3] = t4;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t5 = self.dvi_ptr as usize;
let t6 = (self.font_check[(f - FONT_BASE) as usize].b0() - MIN_QUARTERWORD) as u8;
self.dvi_buf[t5] = t6;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t7 = self.dvi_ptr as usize;
let t8 = (self.font_check[(f - FONT_BASE) as usize].b1() - MIN_QUARTERWORD) as u8;
self.dvi_buf[t7] = t8;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t9 = self.dvi_ptr as usize;
let t10 = (self.font_check[(f - FONT_BASE) as usize].b2() - MIN_QUARTERWORD) as u8;
self.dvi_buf[t9] = t10;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t11 = self.dvi_ptr as usize;
let t12 = (self.font_check[(f - FONT_BASE) as usize].b3() - MIN_QUARTERWORD) as u8;
self.dvi_buf[t11] = t12;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(self.font_size[(f - FONT_BASE) as usize]);
self.dvi_four(self.font_dsize[(f - FONT_BASE) as usize]);
let t13 = self.dvi_ptr as usize;
let t14 = (self.str_start[(self.font_area[(f - FONT_BASE) as usize] + 1) as usize] - self.str_start[self.font_area[(f - FONT_BASE) as usize] as usize]) as u8;
self.dvi_buf[t13] = t14;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t15 = self.dvi_ptr as usize;
let t16 = (self.str_start[(self.font_name[(f - FONT_BASE) as usize] + 1) as usize] - self.str_start[self.font_name[(f - FONT_BASE) as usize] as usize]) as u8;
self.dvi_buf[t15] = t16;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
for t17 in self.str_start[self.font_area[(f - FONT_BASE) as usize] as usize]..=self.str_start[(self.font_area[(f - FONT_BASE) as usize] + 1) as usize] - 1 { k = t17;
let t18 = self.dvi_ptr as usize;
let t19 = self.str_pool[k as usize];
self.dvi_buf[t18] = t19;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
for t20 in self.str_start[self.font_name[(f - FONT_BASE) as usize] as usize]..=self.str_start[(self.font_name[(f - FONT_BASE) as usize] + 1) as usize] - 1 { k = t20;
let t21 = self.dvi_ptr as usize;
let t22 = self.str_pool[k as usize];
self.dvi_buf[t21] = t22;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
}

pub fn movement(&mut self, mut w: i32, mut o: i32) {
let mut mstate: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut k: i32 = Default::default();
q = self.get_node(MOVEMENT_NODE_SIZE);
self.mem[(q + WIDTH_OFFSET) as usize].set_int(w);
let t3 = (q + 2) as usize;
let t4 = self.dvi_offset + self.dvi_ptr;
self.mem[t3].set_int(t4);
if o == DOWN1 {
let t5 = q as usize;
let t6 = self.down_ptr;
self.mem[t5].set_rh(t6);
self.down_ptr = q;
} else {
let t7 = q as usize;
let t8 = self.right_ptr;
self.mem[t7].set_rh(t8);
self.right_ptr = q;
}
p = self.mem[q as usize].rh();
mstate = NONE_SEEN;
'exit_on1: {
'found_on1: {
'not_found_on1: {
while p != 0 {
if self.mem[(p + WIDTH_OFFSET) as usize].int() == w {
match mstate + self.mem[p as usize].lh() {
3 | 4 | 15 | 16 => { // none_seen+yz_ok, none_seen+y_ok, z_seen+yz_ok, z_seen+y_ok
if self.mem[(p + 2) as usize].int() < self.dvi_gone {
break 'not_found_on1;
} else {
k = self.mem[(p + 2) as usize].int() - self.dvi_offset;
if k < 0 {
k = k + self.size.dvi_buf_size;
}
let t9 = k as usize;
let t10 = ((i32::from(self.dvi_buf[k as usize]) + Y1) - DOWN1) as u8;
self.dvi_buf[t9] = t10;
self.mem[p as usize].set_lh(Y_HERE);
break 'found_on1;
}
}
5 | 9 | 11 => { // none_seen+z_ok, y_seen+yz_ok, y_seen+z_ok
if self.mem[(p + 2) as usize].int() < self.dvi_gone {
break 'not_found_on1;
} else {
k = self.mem[(p + 2) as usize].int() - self.dvi_offset;
if k < 0 {
k = k + self.size.dvi_buf_size;
}
let t12 = k as usize;
let t13 = ((i32::from(self.dvi_buf[k as usize]) + Z1) - DOWN1) as u8;
self.dvi_buf[t12] = t13;
self.mem[p as usize].set_lh(Z_HERE);
break 'found_on1;
}
}
1 | 2 | 8 | 13 => { // none_seen+y_here, none_seen+z_here, y_seen+z_here, z_seen+y_here
break 'found_on1;
}
_ => {
}
}
} else {
match mstate + self.mem[p as usize].lh() {
1 => { // none_seen+y_here
mstate = Y_SEEN;
}
2 => { // none_seen+z_here
mstate = Z_SEEN;
}
8 | 13 => { // y_seen+z_here, z_seen+y_here
break 'not_found_on1;
}
_ => {
}
}
}
p = self.mem[p as usize].rh();
}
}
self.mem[q as usize].set_lh(YZ_OK);
if w.abs() >= 8388608 {
let t16 = self.dvi_ptr as usize;
let t17 = (o + 3) as u8;
self.dvi_buf[t16] = t17;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(w);
break 'exit_on1;
}
'l1_on1: {
'l2_on1: {
if w.abs() >= 32768 {
let t18 = self.dvi_ptr as usize;
let t19 = (o + 2) as u8;
self.dvi_buf[t18] = t19;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
if w < 0 {
w = w + 16777216;
}
let t20 = self.dvi_ptr as usize;
let t21 = (w / 65536) as u8;
self.dvi_buf[t20] = t21;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
w = w % 65536;
break 'l2_on1;
}
if w.abs() >= 128 {
let t22 = self.dvi_ptr as usize;
let t23 = (o + 1) as u8;
self.dvi_buf[t22] = t23;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
if w < 0 {
w = w + 65536;
}
break 'l2_on1;
}
let t24 = self.dvi_ptr as usize;
let t25 = (o) as u8;
self.dvi_buf[t24] = t25;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
if w < 0 {
w = w + 256;
}
break 'l1_on1;
}
let t26 = self.dvi_ptr as usize;
let t27 = (w / 256) as u8;
self.dvi_buf[t26] = t27;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
let t28 = self.dvi_ptr as usize;
let t29 = (w % 256) as u8;
self.dvi_buf[t28] = t29;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
break 'exit_on1;
}
let t30 = q as usize;
let t31 = self.mem[p as usize].lh();
self.mem[t30].set_lh(t31);
if self.mem[q as usize].lh() == Y_HERE {
let t32 = self.dvi_ptr as usize;
let t33 = ((o + Y0) - DOWN1) as u8;
self.dvi_buf[t32] = t33;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
while self.mem[q as usize].rh() != p {
q = self.mem[q as usize].rh();
match self.mem[q as usize].lh() {
3 => { // yz_ok
self.mem[q as usize].set_lh(Z_OK);
}
4 => { // y_ok
self.mem[q as usize].set_lh(D_FIXED);
}
_ => {
}
}
}
} else {
let t36 = self.dvi_ptr as usize;
let t37 = ((o + Z0) - DOWN1) as u8;
self.dvi_buf[t36] = t37;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
while self.mem[q as usize].rh() != p {
q = self.mem[q as usize].rh();
match self.mem[q as usize].lh() {
3 => { // yz_ok
self.mem[q as usize].set_lh(Y_OK);
}
5 => { // z_ok
self.mem[q as usize].set_lh(D_FIXED);
}
_ => {
}
}
}
}
}
}

pub fn prune_movements(&mut self, mut l: i32) {
let mut p: i32 = Default::default();
'done_on1: {
while self.down_ptr != 0 {
if self.mem[(self.down_ptr + 2) as usize].int() < l {
break 'done_on1;
}
p = self.down_ptr;
self.down_ptr = self.mem[p as usize].rh();
self.free_node(p, MOVEMENT_NODE_SIZE);
}
}
'exit_on1: {
while self.right_ptr != 0 {
if self.mem[(self.right_ptr + 2) as usize].int() < l {
break 'exit_on1;
}
p = self.right_ptr;
self.right_ptr = self.mem[p as usize].rh();
self.free_node(p, MOVEMENT_NODE_SIZE);
}
}
}

pub fn vlist_out(&mut self) {
let mut left_edge: i32 = Default::default();
let mut top_edge: i32 = Default::default();
let mut save_h: i32 = Default::default();
let mut save_v: i32 = Default::default();
let mut this_box: i32 = Default::default();
let mut g_order: i32 = Default::default();
let mut g_sign: i32 = Default::default();
let mut p: i32 = Default::default();
let mut save_loc: i32 = Default::default();
let mut leader_box: i32 = Default::default();
let mut leader_ht: i32 = Default::default();
let mut lx: i32 = Default::default();
let mut outer_doing_leaders: bool = Default::default();
let mut edge: i32 = Default::default();
let mut glue_temp: f64 = Default::default();
let mut cur_glue: f64 = Default::default();
let mut cur_g: i32 = Default::default();
cur_g = 0;
cur_glue = 0.0;
this_box = self.temp_ptr;
g_order = self.mem[(this_box + LIST_OFFSET) as usize].b1();
g_sign = self.mem[(this_box + LIST_OFFSET) as usize].b0();
p = self.mem[(this_box + LIST_OFFSET) as usize].rh();
self.cur_s = self.cur_s + 1;
if self.cur_s > 0 {
let t1 = self.dvi_ptr as usize;
let t2 = (PUSH) as u8;
self.dvi_buf[t1] = t2;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
if self.cur_s > self.max_push {
self.max_push = self.cur_s;
}
save_loc = self.dvi_offset + self.dvi_ptr;
left_edge = self.cur_h;
self.cur_v = self.cur_v - self.mem[(this_box + HEIGHT_OFFSET) as usize].int();
top_edge = self.cur_v;
while p != 0 {
'next_p_on3: {
if p >= self.hi_mem_min {
self.confusion(839);
} else {
'move_past_on4: {
'fin_rule_on4: {
match self.mem[p as usize].b0() {
0 | 1 => { // hlist_node, vlist_node
if self.mem[(p + LIST_OFFSET) as usize].rh() == 0 {
self.cur_v = (self.cur_v + self.mem[(p + HEIGHT_OFFSET) as usize].int()) + self.mem[(p + DEPTH_OFFSET) as usize].int();
} else {
self.cur_v = self.cur_v + self.mem[(p + HEIGHT_OFFSET) as usize].int();
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
save_h = self.dvi_h;
save_v = self.dvi_v;
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = left_edge - self.mem[(p + 4) as usize].int();
} else {
self.cur_h = left_edge + self.mem[(p + 4) as usize].int();
}
self.temp_ptr = p;
if self.mem[p as usize].b0() == VLIST_NODE {
self.vlist_out();
} else {
self.hlist_out();
}
self.dvi_h = save_h;
self.dvi_v = save_v;
self.cur_v = save_v + self.mem[(p + DEPTH_OFFSET) as usize].int();
self.cur_h = left_edge;
}
}
2 => { // rule_node
self.rule_ht = self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.rule_dp = self.mem[(p + DEPTH_OFFSET) as usize].int();
self.rule_wd = self.mem[(p + WIDTH_OFFSET) as usize].int();
break 'fin_rule_on4;
}
8 => { // whatsit_node
self.temp_ptr = this_box;
self.out_what(p);
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
self.cur_v = (self.cur_v + self.mem[(p + HEIGHT_OFFSET) as usize].int()) + self.mem[(p + DEPTH_OFFSET) as usize].int();
}
}
10 => { // glue_node
self.g = self.mem[(p + 1) as usize].lh();
self.rule_ht = self.mem[(self.g + WIDTH_OFFSET) as usize].int() - cur_g;
if g_sign != NORMAL {
if g_sign == STRETCHING {
if self.mem[self.g as usize].b0() == g_order {
cur_glue = cur_glue + f64::from(self.mem[(self.g + 2) as usize].int());
glue_temp = self.mem[(this_box + GLUE_OFFSET) as usize].gr() * cur_glue;
if glue_temp > 1000000000.0 {
glue_temp = 1000000000.0;
} else {
if glue_temp < (-1000000000.0) {
glue_temp = -1000000000.0;
}
}
cur_g = round(glue_temp);
}
} else {
if self.mem[self.g as usize].b1() == g_order {
cur_glue = cur_glue - f64::from(self.mem[(self.g + 3) as usize].int());
glue_temp = self.mem[(this_box + GLUE_OFFSET) as usize].gr() * cur_glue;
if glue_temp > 1000000000.0 {
glue_temp = 1000000000.0;
} else {
if glue_temp < (-1000000000.0) {
glue_temp = -1000000000.0;
}
}
cur_g = round(glue_temp);
}
}
}
self.rule_ht = self.rule_ht + cur_g;
if self.mem[p as usize].b1() >= A_LEADERS {
leader_box = self.mem[(p + 1) as usize].rh();
if self.mem[leader_box as usize].b0() == RULE_NODE {
self.rule_wd = self.mem[(leader_box + WIDTH_OFFSET) as usize].int();
self.rule_dp = 0;
break 'fin_rule_on4;
}
leader_ht = self.mem[(leader_box + HEIGHT_OFFSET) as usize].int() + self.mem[(leader_box + DEPTH_OFFSET) as usize].int();
if (leader_ht > 0) && (self.rule_ht > 0) {
self.rule_ht = self.rule_ht + 10;
edge = self.cur_v + self.rule_ht;
lx = 0;
if self.mem[p as usize].b1() == A_LEADERS {
save_v = self.cur_v;
self.cur_v = top_edge + (leader_ht * ((self.cur_v - top_edge) / leader_ht));
if self.cur_v < save_v {
self.cur_v = self.cur_v + leader_ht;
}
} else {
self.lq = self.rule_ht / leader_ht;
self.lr = self.rule_ht % leader_ht;
if self.mem[p as usize].b1() == C_LEADERS {
self.cur_v = self.cur_v + (self.lr / 2);
} else {
lx = self.lr / (self.lq + 1);
self.cur_v = self.cur_v + ((self.lr - ((self.lq - 1) * lx)) / 2);
}
}
while (self.cur_v + leader_ht) <= edge {
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = left_edge - self.mem[(leader_box + 4) as usize].int();
} else {
self.cur_h = left_edge + self.mem[(leader_box + 4) as usize].int();
}
if self.cur_h != self.dvi_h {
self.movement(self.cur_h - self.dvi_h, RIGHT1);
self.dvi_h = self.cur_h;
}
save_h = self.dvi_h;
self.cur_v = self.cur_v + self.mem[(leader_box + HEIGHT_OFFSET) as usize].int();
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
save_v = self.dvi_v;
self.temp_ptr = leader_box;
outer_doing_leaders = self.doing_leaders;
self.doing_leaders = true;
if self.mem[leader_box as usize].b0() == VLIST_NODE {
self.vlist_out();
} else {
self.hlist_out();
}
self.doing_leaders = outer_doing_leaders;
self.dvi_v = save_v;
self.dvi_h = save_h;
self.cur_h = left_edge;
self.cur_v = ((save_v - self.mem[(leader_box + HEIGHT_OFFSET) as usize].int()) + leader_ht) + lx;
}
self.cur_v = edge - 10;
break 'next_p_on3;
}
}
break 'move_past_on4;
}
11 => { // kern_node
self.cur_v = self.cur_v + self.mem[(p + WIDTH_OFFSET) as usize].int();
}
_ => {
}
}
break 'next_p_on3;
}
if self.rule_wd == (-1073741824) {
self.rule_wd = self.mem[(this_box + WIDTH_OFFSET) as usize].int();
}
self.rule_ht = self.rule_ht + self.rule_dp;
self.cur_v = self.cur_v + self.rule_ht;
if (self.rule_ht > 0) && (self.rule_wd > 0) {
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = self.cur_h - self.rule_wd;
}
if self.cur_h != self.dvi_h {
self.movement(self.cur_h - self.dvi_h, RIGHT1);
self.dvi_h = self.cur_h;
}
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
let t5 = self.dvi_ptr as usize;
let t6 = (PUT_RULE) as u8;
self.dvi_buf[t5] = t6;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(self.rule_ht);
self.dvi_four(self.rule_wd);
self.cur_h = left_edge;
}
break 'next_p_on3;
}
self.cur_v = self.cur_v + self.rule_ht;
}
}
p = self.mem[p as usize].rh();
}
self.prune_movements(save_loc);
if self.cur_s > 0 {
self.dvi_pop(save_loc);
}
self.cur_s = self.cur_s - 1;
}

pub fn special_out(&mut self, mut p: i32) {
let mut old_setting: i32 = Default::default();
let mut k: i32 = Default::default();
if self.cur_h != self.dvi_h {
self.movement(self.cur_h - self.dvi_h, RIGHT1);
self.dvi_h = self.cur_h;
}
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
old_setting = self.selector;
self.selector = NEW_STRING;
self.show_token_list(self.mem[self.mem[(p + 1) as usize].rh() as usize].rh(), 0, self.size.pool_size - self.pool_ptr);
self.selector = old_setting;
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
if (self.pool_ptr - self.str_start[self.str_ptr as usize]) < 256 {
let t1 = self.dvi_ptr as usize;
let t2 = (XXX1) as u8;
self.dvi_buf[t1] = t2;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t3 = self.dvi_ptr as usize;
let t4 = (self.pool_ptr - self.str_start[self.str_ptr as usize]) as u8;
self.dvi_buf[t3] = t4;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
} else {
let t5 = self.dvi_ptr as usize;
let t6 = (XXX4) as u8;
self.dvi_buf[t5] = t6;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(self.pool_ptr - self.str_start[self.str_ptr as usize]);
}
for t7 in self.str_start[self.str_ptr as usize]..=self.pool_ptr - 1 { k = t7;
let t8 = self.dvi_ptr as usize;
let t9 = self.str_pool[k as usize];
self.dvi_buf[t8] = t9;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
self.pool_ptr = self.str_start[self.str_ptr as usize];
}

pub fn write_out(&mut self, mut p: i32) {
let mut old_setting: i32 = Default::default();
let mut old_mode: i32 = Default::default();
let mut j: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = self.get_avail();
self.mem[q as usize].set_lh(RIGHT_BRACE_TOKEN + 125);
r = self.get_avail();
self.mem[q as usize].set_rh(r);
self.mem[r as usize].set_lh(4095 + END_WRITE);
self.begin_token_list(q, INSERTED);
self.begin_token_list(self.mem[(p + 1) as usize].rh(), WRITE_TEXT);
q = self.get_avail();
self.mem[q as usize].set_lh(LEFT_BRACE_TOKEN + 123);
self.begin_token_list(q, INSERTED);
old_mode = self.cur_list.mode_field;
self.cur_list.mode_field = 0;
self.cur_cs = self.write_loc;
q = self.scan_toks(false, true);
self.get_token();
if self.cur_tok != (4095 + END_WRITE) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1306);
self.help_ptr = 2;
self.help_line[1] = 1307;
self.help_line[0] = 1024;
self.error();
loop {
self.get_token();
if self.cur_tok == (4095 + END_WRITE) { break; } }
}
self.cur_list.mode_field = old_mode;
self.end_token_list();
old_setting = self.selector;
j = self.mem[(p + 1) as usize].lh();
if self.write_open[j as usize] {
self.selector = j;
} else {
if (j == 17) && (self.selector == TERM_AND_LOG) {
self.selector = LOG_ONLY;
}
self.print_nl(339);
}
self.token_show(self.def_ref);
self.print_ln();
self.flush_list(self.def_ref);
self.selector = old_setting;
}

pub fn out_what(&mut self, mut p: i32) {
let mut j: i32 = Default::default();
match self.mem[p as usize].b1() {
0 | 1 | 2 => { // open_node, write_node, close_node
if !self.doing_leaders {
j = self.mem[(p + 1) as usize].lh();
if self.mem[p as usize].b1() == WRITE_NODE {
self.write_out(p);
} else {
if self.write_open[j as usize] {
self.a_close(Stream::WriteFile(j));
}
if self.mem[p as usize].b1() == CLOSE_NODE {
self.write_open[j as usize] = false;
} else {
if j < 16 {
self.cur_name = self.mem[(p + 1) as usize].rh();
self.cur_area = self.mem[(p + 2) as usize].lh();
self.cur_ext = self.mem[(p + 2) as usize].rh();
if self.cur_ext == 339 {
self.cur_ext = 802;
}
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
while !self.a_open_out(Stream::WriteFile(j)) {
self.prompt_file_name(1308, 802);
}
self.write_open[j as usize] = true;
}
}
}
}
}
3 => { // special_node
self.special_out(p);
}
4 => { // language_node
}
_ => {
self.ltx_out_node(p);
}
}
}

pub fn new_edge(&mut self, mut s: i32, mut w: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(EDGE_NODE_SIZE);
self.mem[p as usize].set_b0(EDGE_NODE);
self.mem[p as usize].set_b1(s);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(w);
self.mem[(p + DEPTH_OFFSET) as usize].set_int(0);
result = p;
result }

pub fn reverse(&mut self, mut this_box: i32, mut t: i32, mut cur_g: i32, mut cur_glue: f64) -> i32 {
let mut result: i32 = Default::default();
let mut l: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut g_order: i32 = Default::default();
let mut g_sign: i32 = Default::default();
let mut glue_temp: f64 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
g_order = self.mem[(this_box + LIST_OFFSET) as usize].b1();
g_sign = self.mem[(this_box + LIST_OFFSET) as usize].b0();
l = t;
p = self.temp_ptr;
m = 0;
n = 0;
'done_on1: {
loop {
while p != 0 {
'reswitch_again2: loop {
if p >= self.hi_mem_min {
loop {
self.f = self.mem[p as usize].b0();
self.c = self.mem[p as usize].b1();
self.cur_h = self.cur_h + self.font_info[(self.width_base[(self.f - FONT_BASE) as usize] + self.font_info[(self.char_base[(self.f - FONT_BASE) as usize] + self.c) as usize].b0()) as usize].int();
q = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(l);
l = p;
p = q;
if !(p >= self.hi_mem_min) { break; } }
} else {
q = self.mem[p as usize].rh();
'next_p_on4: {
match self.mem[p as usize].b0() {
0 | 1 | 2 | 11 => { // hlist_node, vlist_node, rule_node, kern_node
self.rule_wd = self.mem[(p + WIDTH_OFFSET) as usize].int();
}
10 => { // glue_node
self.g = self.mem[(p + 1) as usize].lh();
self.rule_wd = self.mem[(self.g + WIDTH_OFFSET) as usize].int() - cur_g;
if g_sign != NORMAL {
if g_sign == STRETCHING {
if self.mem[self.g as usize].b0() == g_order {
cur_glue = cur_glue + f64::from(self.mem[(self.g + 2) as usize].int());
glue_temp = self.mem[(this_box + GLUE_OFFSET) as usize].gr() * cur_glue;
if glue_temp > 1000000000.0 {
glue_temp = 1000000000.0;
} else {
if glue_temp < (-1000000000.0) {
glue_temp = -1000000000.0;
}
}
cur_g = round(glue_temp);
}
} else {
if self.mem[self.g as usize].b1() == g_order {
cur_glue = cur_glue - f64::from(self.mem[(self.g + 3) as usize].int());
glue_temp = self.mem[(this_box + GLUE_OFFSET) as usize].gr() * cur_glue;
if glue_temp > 1000000000.0 {
glue_temp = 1000000000.0;
} else {
if glue_temp < (-1000000000.0) {
glue_temp = -1000000000.0;
}
}
cur_g = round(glue_temp);
}
}
}
self.rule_wd = self.rule_wd + cur_g;
if ((g_sign == STRETCHING) && (self.mem[self.g as usize].b0() == g_order)) || ((g_sign == SHRINKING) && (self.mem[self.g as usize].b1() == g_order)) {
if self.mem[self.g as usize].rh() == 0 {
self.free_node(self.g, GLUE_SPEC_SIZE);
} else {
let t5 = self.g as usize;
let t6 = self.mem[self.g as usize].rh() - 1;
self.mem[t5].set_rh(t6);
}
if self.mem[p as usize].b1() < A_LEADERS {
self.mem[p as usize].set_b0(KERN_NODE);
let t8 = (p + WIDTH_OFFSET) as usize;
let t9 = self.rule_wd;
self.mem[t8].set_int(t9);
} else {
self.g = self.get_node(GLUE_SPEC_SIZE);
let t10 = self.g as usize;
let t11 = FILLL + 1;
self.mem[t10].set_b0(t11);
let t12 = self.g as usize;
let t13 = FILLL + 1;
self.mem[t12].set_b1(t13);
let t14 = (self.g + WIDTH_OFFSET) as usize;
let t15 = self.rule_wd;
self.mem[t14].set_int(t15);
let t16 = (self.g + 2) as usize;
self.mem[t16].set_int(0);
let t17 = (self.g + 3) as usize;
self.mem[t17].set_int(0);
let t18 = (p + 1) as usize;
let t19 = self.g;
self.mem[t18].set_lh(t19);
}
}
}
6 => { // ligature_node
self.flush_node_list(self.mem[(p + 1) as usize].rh());
self.temp_ptr = p;
p = self.get_avail();
let t20 = p as usize;
let t21 = self.mem[(self.temp_ptr + 1) as usize];
self.mem[t20] = t21;
self.mem[p as usize].set_rh(q);
self.free_node(self.temp_ptr, SMALL_NODE_SIZE);
continue 'reswitch_again2;
}
9 => { // math_node
self.rule_wd = self.mem[(p + WIDTH_OFFSET) as usize].int();
if (self.mem[p as usize].b1() & 1 != 0) {
if self.mem[self.lr_ptr as usize].lh() != ((L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE) {
self.mem[p as usize].set_b0(KERN_NODE);
self.lr_problems = self.lr_problems + 1;
} else {
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t24 = self.temp_ptr as usize;
let t25 = self.avail;
self.mem[t24].set_rh(t25);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
if n > 0 {
n = n - 1;
let t26 = p as usize;
let t27 = self.mem[p as usize].b1() - 1;
self.mem[t26].set_b1(t27);
} else {
self.mem[p as usize].set_b0(KERN_NODE);
if m > 0 {
m = m - 1;
} else {
self.free_node(p, SMALL_NODE_SIZE);
self.mem[t as usize].set_rh(q);
let t30 = (t + WIDTH_OFFSET) as usize;
let t31 = self.rule_wd;
self.mem[t30].set_int(t31);
let t32 = (t + DEPTH_OFFSET) as usize;
let t33 = (-self.cur_h) - self.rule_wd;
self.mem[t32].set_int(t33);
break 'done_on1;
}
}
}
} else {
self.temp_ptr = self.get_avail();
let t34 = self.temp_ptr as usize;
let t35 = (L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t34].set_lh(t35);
let t36 = self.temp_ptr as usize;
let t37 = self.lr_ptr;
self.mem[t36].set_rh(t37);
self.lr_ptr = self.temp_ptr;
if (n > 0) || ((self.mem[p as usize].b1() / R_CODE) != self.cur_dir) {
n = n + 1;
let t38 = p as usize;
let t39 = self.mem[p as usize].b1() + 1;
self.mem[t38].set_b1(t39);
} else {
self.mem[p as usize].set_b0(KERN_NODE);
m = m + 1;
}
}
}
14 => { // edge_node
self.confusion(1370);
}
_ => {
break 'next_p_on4;
}
}
self.cur_h = self.cur_h + self.rule_wd;
}
self.mem[p as usize].set_rh(l);
if self.mem[p as usize].b0() == KERN_NODE {
if (self.rule_wd == 0) || (l == 0) {
self.free_node(p, SMALL_NODE_SIZE);
p = l;
}
}
l = p;
p = q;
}
break; }
}
if ((t == 0) && (m == 0)) && (n == 0) {
break 'done_on1;
}
p = self.new_math(0, self.mem[self.lr_ptr as usize].lh());
self.lr_problems = self.lr_problems + 10000;
}
}
result = l;
result }

pub fn hlist_out(&mut self) {
let mut base_line: i32 = Default::default();
let mut left_edge: i32 = Default::default();
let mut save_h: i32 = Default::default();
let mut save_v: i32 = Default::default();
let mut this_box: i32 = Default::default();
let mut g_order: i32 = Default::default();
let mut g_sign: i32 = Default::default();
let mut p: i32 = Default::default();
let mut save_loc: i32 = Default::default();
let mut leader_box: i32 = Default::default();
let mut leader_wd: i32 = Default::default();
let mut lx: i32 = Default::default();
let mut outer_doing_leaders: bool = Default::default();
let mut edge: i32 = Default::default();
let mut prev_p: i32 = Default::default();
let mut glue_temp: f64 = Default::default();
let mut cur_glue: f64 = Default::default();
let mut cur_g: i32 = Default::default();
cur_g = 0;
cur_glue = 0.0;
this_box = self.temp_ptr;
g_order = self.mem[(this_box + LIST_OFFSET) as usize].b1();
g_sign = self.mem[(this_box + LIST_OFFSET) as usize].b0();
p = self.mem[(this_box + LIST_OFFSET) as usize].rh();
self.cur_s = self.cur_s + 1;
if self.cur_s > 0 {
let t1 = self.dvi_ptr as usize;
let t2 = (PUSH) as u8;
self.dvi_buf[t1] = t2;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
if self.cur_s > self.max_push {
self.max_push = self.cur_s;
}
save_loc = self.dvi_offset + self.dvi_ptr;
base_line = self.cur_v;
prev_p = this_box + LIST_OFFSET;
if self.etex_mode == 1 {
self.temp_ptr = self.get_avail();
let t3 = self.temp_ptr as usize;
self.mem[t3].set_lh(BEFORE);
let t4 = self.temp_ptr as usize;
let t5 = self.lr_ptr;
self.mem[t4].set_rh(t5);
self.lr_ptr = self.temp_ptr;
if (self.mem[this_box as usize].b1() - MIN_QUARTERWORD) == DLIST {
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_dir = LEFT_TO_RIGHT;
self.cur_h = self.cur_h - self.mem[(this_box + WIDTH_OFFSET) as usize].int();
} else {
self.mem[this_box as usize].set_b1(0 + MIN_QUARTERWORD);
}
}
if (self.cur_dir == RIGHT_TO_LEFT) && ((self.mem[this_box as usize].b1() - MIN_QUARTERWORD) != REVERSED) {
save_h = self.cur_h;
self.temp_ptr = p;
p = self.new_kern(0);
let t7 = prev_p as usize;
self.mem[t7].set_rh(p);
self.cur_h = 0;
let t8 = self.reverse(this_box, 0, cur_g, cur_glue);
let t9 = p as usize;
self.mem[t9].set_rh(t8);
let t10 = (p + WIDTH_OFFSET) as usize;
let t11 = -self.cur_h;
self.mem[t10].set_int(t11);
self.cur_h = save_h;
self.mem[this_box as usize].set_b1(REVERSED + MIN_QUARTERWORD);
}
}
left_edge = self.cur_h;
if self.open_links > 0 {
self.ltx_line(this_box);
}
while p != 0 {
'reswitch_again13: loop {
if p >= self.hi_mem_min {
if self.cur_h != self.dvi_h {
self.movement(self.cur_h - self.dvi_h, RIGHT1);
self.dvi_h = self.cur_h;
}
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
loop {
self.f = self.mem[p as usize].b0();
self.c = self.mem[p as usize].b1();
if self.f != self.dvi_f {
if !self.font_used[(self.f - FONT_BASE) as usize] {
self.dvi_font_def(self.f);
let t14 = (self.f - FONT_BASE) as usize;
self.font_used[t14] = true;
}
if self.f <= (64 + FONT_BASE) {
let t15 = self.dvi_ptr as usize;
let t16 = (((self.f - FONT_BASE) - 1) + FNT_NUM_0) as u8;
self.dvi_buf[t15] = t16;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
} else {
let t17 = self.dvi_ptr as usize;
let t18 = (FNT1) as u8;
self.dvi_buf[t17] = t18;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t19 = self.dvi_ptr as usize;
let t20 = ((self.f - FONT_BASE) - 1) as u8;
self.dvi_buf[t19] = t20;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
self.dvi_f = self.f;
}
if self.c >= (128 + MIN_QUARTERWORD) {
let t21 = self.dvi_ptr as usize;
let t22 = (SET1) as u8;
self.dvi_buf[t21] = t22;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
let t23 = self.dvi_ptr as usize;
let t24 = (self.c - MIN_QUARTERWORD) as u8;
self.dvi_buf[t23] = t24;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.cur_h = self.cur_h + self.font_info[(self.width_base[(self.f - FONT_BASE) as usize] + self.font_info[(self.char_base[(self.f - FONT_BASE) as usize] + self.c) as usize].b0()) as usize].int();
prev_p = self.mem[prev_p as usize].rh();
p = self.mem[p as usize].rh();
if !(p >= self.hi_mem_min) { break; } }
self.dvi_h = self.cur_h;
} else {
'next_p_on25: {
'move_past_on25: {
'fin_rule_on25: {
match self.mem[p as usize].b0() {
0 | 1 => { // hlist_node, vlist_node
if self.mem[(p + LIST_OFFSET) as usize].rh() == 0 {
self.cur_h = self.cur_h + self.mem[(p + WIDTH_OFFSET) as usize].int();
} else {
save_h = self.dvi_h;
save_v = self.dvi_v;
self.cur_v = base_line + self.mem[(p + 4) as usize].int();
self.temp_ptr = p;
edge = self.cur_h + self.mem[(p + WIDTH_OFFSET) as usize].int();
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = edge;
}
if self.mem[p as usize].b0() == VLIST_NODE {
self.vlist_out();
} else {
self.hlist_out();
}
self.dvi_h = save_h;
self.dvi_v = save_v;
self.cur_h = edge;
self.cur_v = base_line;
}
}
2 => { // rule_node
self.rule_ht = self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.rule_dp = self.mem[(p + DEPTH_OFFSET) as usize].int();
self.rule_wd = self.mem[(p + WIDTH_OFFSET) as usize].int();
break 'fin_rule_on25;
}
8 => { // whatsit_node
self.temp_ptr = this_box;
self.out_what(p);
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
self.cur_h = self.cur_h + self.mem[(p + WIDTH_OFFSET) as usize].int();
}
}
10 => { // glue_node
self.g = self.mem[(p + 1) as usize].lh();
self.rule_wd = self.mem[(self.g + WIDTH_OFFSET) as usize].int() - cur_g;
if g_sign != NORMAL {
if g_sign == STRETCHING {
if self.mem[self.g as usize].b0() == g_order {
cur_glue = cur_glue + f64::from(self.mem[(self.g + 2) as usize].int());
glue_temp = self.mem[(this_box + GLUE_OFFSET) as usize].gr() * cur_glue;
if glue_temp > 1000000000.0 {
glue_temp = 1000000000.0;
} else {
if glue_temp < (-1000000000.0) {
glue_temp = -1000000000.0;
}
}
cur_g = round(glue_temp);
}
} else {
if self.mem[self.g as usize].b1() == g_order {
cur_glue = cur_glue - f64::from(self.mem[(self.g + 3) as usize].int());
glue_temp = self.mem[(this_box + GLUE_OFFSET) as usize].gr() * cur_glue;
if glue_temp > 1000000000.0 {
glue_temp = 1000000000.0;
} else {
if glue_temp < (-1000000000.0) {
glue_temp = -1000000000.0;
}
}
cur_g = round(glue_temp);
}
}
}
self.rule_wd = self.rule_wd + cur_g;
if self.etex_mode == 1 {
if ((g_sign == STRETCHING) && (self.mem[self.g as usize].b0() == g_order)) || ((g_sign == SHRINKING) && (self.mem[self.g as usize].b1() == g_order)) {
if self.mem[self.g as usize].rh() == 0 {
self.free_node(self.g, GLUE_SPEC_SIZE);
} else {
let t26 = self.g as usize;
let t27 = self.mem[self.g as usize].rh() - 1;
self.mem[t26].set_rh(t27);
}
if self.mem[p as usize].b1() < A_LEADERS {
self.mem[p as usize].set_b0(KERN_NODE);
let t29 = (p + WIDTH_OFFSET) as usize;
let t30 = self.rule_wd;
self.mem[t29].set_int(t30);
} else {
self.g = self.get_node(GLUE_SPEC_SIZE);
let t31 = self.g as usize;
let t32 = FILLL + 1;
self.mem[t31].set_b0(t32);
let t33 = self.g as usize;
let t34 = FILLL + 1;
self.mem[t33].set_b1(t34);
let t35 = (self.g + WIDTH_OFFSET) as usize;
let t36 = self.rule_wd;
self.mem[t35].set_int(t36);
let t37 = (self.g + 2) as usize;
self.mem[t37].set_int(0);
let t38 = (self.g + 3) as usize;
self.mem[t38].set_int(0);
let t39 = (p + 1) as usize;
let t40 = self.g;
self.mem[t39].set_lh(t40);
}
}
}
if self.mem[p as usize].b1() >= A_LEADERS {
leader_box = self.mem[(p + 1) as usize].rh();
if self.mem[leader_box as usize].b0() == RULE_NODE {
self.rule_ht = self.mem[(leader_box + HEIGHT_OFFSET) as usize].int();
self.rule_dp = self.mem[(leader_box + DEPTH_OFFSET) as usize].int();
break 'fin_rule_on25;
}
leader_wd = self.mem[(leader_box + WIDTH_OFFSET) as usize].int();
if (leader_wd > 0) && (self.rule_wd > 0) {
self.rule_wd = self.rule_wd + 10;
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = self.cur_h - 10;
}
edge = self.cur_h + self.rule_wd;
lx = 0;
if self.mem[p as usize].b1() == A_LEADERS {
save_h = self.cur_h;
self.cur_h = left_edge + (leader_wd * ((self.cur_h - left_edge) / leader_wd));
if self.cur_h < save_h {
self.cur_h = self.cur_h + leader_wd;
}
} else {
self.lq = self.rule_wd / leader_wd;
self.lr = self.rule_wd % leader_wd;
if self.mem[p as usize].b1() == C_LEADERS {
self.cur_h = self.cur_h + (self.lr / 2);
} else {
lx = self.lr / (self.lq + 1);
self.cur_h = self.cur_h + ((self.lr - ((self.lq - 1) * lx)) / 2);
}
}
while (self.cur_h + leader_wd) <= edge {
self.cur_v = base_line + self.mem[(leader_box + 4) as usize].int();
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
save_v = self.dvi_v;
if self.cur_h != self.dvi_h {
self.movement(self.cur_h - self.dvi_h, RIGHT1);
self.dvi_h = self.cur_h;
}
save_h = self.dvi_h;
self.temp_ptr = leader_box;
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = self.cur_h + leader_wd;
}
outer_doing_leaders = self.doing_leaders;
self.doing_leaders = true;
if self.mem[leader_box as usize].b0() == VLIST_NODE {
self.vlist_out();
} else {
self.hlist_out();
}
self.doing_leaders = outer_doing_leaders;
self.dvi_v = save_v;
self.dvi_h = save_h;
self.cur_v = base_line;
self.cur_h = (save_h + leader_wd) + lx;
}
if self.cur_dir == RIGHT_TO_LEFT {
self.cur_h = edge;
} else {
self.cur_h = edge - 10;
}
break 'next_p_on25;
}
}
break 'move_past_on25;
}
11 => { // kern_node
self.cur_h = self.cur_h + self.mem[(p + WIDTH_OFFSET) as usize].int();
}
9 => { // math_node
if self.etex_mode == 1 {
if (self.mem[p as usize].b1() & 1 != 0) {
if self.mem[self.lr_ptr as usize].lh() == ((L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE) {
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t41 = self.temp_ptr as usize;
let t42 = self.avail;
self.mem[t41].set_rh(t42);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
} else {
if self.mem[p as usize].b1() > L_CODE {
self.lr_problems = self.lr_problems + 1;
}
}
} else {
self.temp_ptr = self.get_avail();
let t43 = self.temp_ptr as usize;
let t44 = (L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t43].set_lh(t44);
let t45 = self.temp_ptr as usize;
let t46 = self.lr_ptr;
self.mem[t45].set_rh(t46);
self.lr_ptr = self.temp_ptr;
if (self.mem[p as usize].b1() / R_CODE) != self.cur_dir {
save_h = self.cur_h;
self.temp_ptr = self.mem[p as usize].rh();
self.rule_wd = self.mem[(p + WIDTH_OFFSET) as usize].int();
self.free_node(p, SMALL_NODE_SIZE);
self.cur_dir = 1 - self.cur_dir;
p = self.new_edge(self.cur_dir, self.rule_wd);
let t47 = prev_p as usize;
self.mem[t47].set_rh(p);
self.cur_h = (self.cur_h - left_edge) + self.rule_wd;
let t52 = { let t48 = this_box; let t49 = self.new_edge(1 - self.cur_dir, 0); let t50 = cur_g; let t51 = cur_glue; self.reverse(t48, t49, t50, t51) };
let t53 = p as usize;
self.mem[t53].set_rh(t52);
let t54 = (p + DEPTH_OFFSET) as usize;
let t55 = self.cur_h;
self.mem[t54].set_int(t55);
self.cur_dir = 1 - self.cur_dir;
self.cur_h = save_h;
continue 'reswitch_again13;
}
}
self.mem[p as usize].set_b0(KERN_NODE);
}
self.cur_h = self.cur_h + self.mem[(p + WIDTH_OFFSET) as usize].int();
}
6 => { // ligature_node
let t57 = (self.size.mem_top - 12) as usize;
let t58 = self.mem[(p + 1) as usize];
self.mem[t57] = t58;
let t59 = (self.size.mem_top - 12) as usize;
let t60 = self.mem[p as usize].rh();
self.mem[t59].set_rh(t60);
p = self.size.mem_top - 12;
continue 'reswitch_again13;
}
14 => { // edge_node
self.cur_h = self.cur_h + self.mem[(p + WIDTH_OFFSET) as usize].int();
left_edge = self.cur_h + self.mem[(p + DEPTH_OFFSET) as usize].int();
self.cur_dir = self.mem[p as usize].b1();
}
_ => {
}
}
break 'next_p_on25;
}
if self.rule_ht == (-1073741824) {
self.rule_ht = self.mem[(this_box + HEIGHT_OFFSET) as usize].int();
}
if self.rule_dp == (-1073741824) {
self.rule_dp = self.mem[(this_box + DEPTH_OFFSET) as usize].int();
}
self.rule_ht = self.rule_ht + self.rule_dp;
if (self.rule_ht > 0) && (self.rule_wd > 0) {
if self.cur_h != self.dvi_h {
self.movement(self.cur_h - self.dvi_h, RIGHT1);
self.dvi_h = self.cur_h;
}
self.cur_v = base_line + self.rule_dp;
if self.cur_v != self.dvi_v {
self.movement(self.cur_v - self.dvi_v, DOWN1);
self.dvi_v = self.cur_v;
}
let t61 = self.dvi_ptr as usize;
let t62 = (SET_RULE) as u8;
self.dvi_buf[t61] = t62;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(self.rule_ht);
self.dvi_four(self.rule_wd);
self.cur_v = base_line;
self.dvi_h = self.dvi_h + self.rule_wd;
}
}
self.cur_h = self.cur_h + self.rule_wd;
}
prev_p = p;
p = self.mem[p as usize].rh();
}
break; }
}
if self.etex_mode == 1 {
while self.mem[self.lr_ptr as usize].lh() != BEFORE {
if self.mem[self.lr_ptr as usize].lh() > L_CODE {
self.lr_problems = self.lr_problems + 10000;
}
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t63 = self.temp_ptr as usize;
let t64 = self.avail;
self.mem[t63].set_rh(t64);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
}
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t65 = self.temp_ptr as usize;
let t66 = self.avail;
self.mem[t65].set_rh(t66);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
if (self.mem[this_box as usize].b1() - MIN_QUARTERWORD) == DLIST {
self.cur_dir = RIGHT_TO_LEFT;
}
}
self.prune_movements(save_loc);
if self.cur_s > 0 {
self.dvi_pop(save_loc);
}
self.cur_s = self.cur_s - 1;
}

pub fn ship_out(&mut self, mut p: i32) {
let mut page_loc: i32 = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut s: i32 = Default::default();
let mut old_setting: i32 = Default::default();
if self.eqtb[(INT_BASE + TRACING_OUTPUT_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.print_nl(339);
self.print_ln();
self.print(840);
}
if self.term_offset > (self.size.max_print_line - 9) {
self.print_ln();
} else {
if (self.term_offset > 0) || (self.file_offset > 0) {
self.print_char(32);
}
}
self.print_char(91);
j = 9;
while (self.eqtb[(COUNT_BASE + j - ACTIVE_BASE) as usize].int() == 0) && (j > 0) {
j = j - 1;
}
for t2 in 0..=j { k = t2;
self.print_int(self.eqtb[(COUNT_BASE + k - ACTIVE_BASE) as usize].int());
if k < j {
self.print_char(46);
}
}
self.flush_terminal();
if self.eqtb[(INT_BASE + TRACING_OUTPUT_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.print_char(93);
self.begin_diagnostic();
self.show_box(p);
self.end_diagnostic(true);
}
'done_on1: {
if (((self.mem[(p + HEIGHT_OFFSET) as usize].int() > 1073741823) || (self.mem[(p + DEPTH_OFFSET) as usize].int() > 1073741823)) || (((self.mem[(p + HEIGHT_OFFSET) as usize].int() + self.mem[(p + DEPTH_OFFSET) as usize].int()) + self.eqtb[(DIMEN_BASE + V_OFFSET_CODE - ACTIVE_BASE) as usize].int()) > 1073741823)) || ((self.mem[(p + WIDTH_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + H_OFFSET_CODE - ACTIVE_BASE) as usize].int()) > 1073741823) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(844);
self.help_ptr = 2;
self.help_line[1] = 845;
self.help_line[0] = 846;
self.error();
if self.eqtb[(INT_BASE + TRACING_OUTPUT_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.begin_diagnostic();
self.print_nl(847);
self.show_box(p);
self.end_diagnostic(true);
}
break 'done_on1;
}
if ((self.mem[(p + HEIGHT_OFFSET) as usize].int() + self.mem[(p + DEPTH_OFFSET) as usize].int()) + self.eqtb[(DIMEN_BASE + V_OFFSET_CODE - ACTIVE_BASE) as usize].int()) > self.max_v {
self.max_v = (self.mem[(p + HEIGHT_OFFSET) as usize].int() + self.mem[(p + DEPTH_OFFSET) as usize].int()) + self.eqtb[(DIMEN_BASE + V_OFFSET_CODE - ACTIVE_BASE) as usize].int();
}
if (self.mem[(p + WIDTH_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + H_OFFSET_CODE - ACTIVE_BASE) as usize].int()) > self.max_h {
self.max_h = self.mem[(p + WIDTH_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + H_OFFSET_CODE - ACTIVE_BASE) as usize].int();
}
self.dvi_h = 0;
self.dvi_v = 0;
self.cur_h = self.eqtb[(DIMEN_BASE + H_OFFSET_CODE - ACTIVE_BASE) as usize].int();
self.dvi_f = FONT_BASE;
if self.output_file_name == 0 {
if self.job_name == 0 {
self.open_log_file();
}
self.pack_job_name(805);
while !self.b_open_out(Stream::DviFile) {
self.prompt_file_name(806, 805);
}
self.output_file_name = self.b_make_name_string(Stream::DviFile);
}
if self.total_pages == 0 {
let t5 = self.dvi_ptr as usize;
let t6 = (PRE) as u8;
self.dvi_buf[t5] = t6;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
let t7 = self.dvi_ptr as usize;
let t8 = (ID_BYTE) as u8;
self.dvi_buf[t7] = t8;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.dvi_four(25400000);
self.dvi_four(473628672);
self.prepare_mag();
self.dvi_four(self.eqtb[(INT_BASE + MAG_CODE - ACTIVE_BASE) as usize].int());
old_setting = self.selector;
self.selector = NEW_STRING;
self.print(838);
self.print_int(self.eqtb[(INT_BASE + YEAR_CODE - ACTIVE_BASE) as usize].int());
self.print_char(46);
self.print_two(self.eqtb[(INT_BASE + MONTH_CODE - ACTIVE_BASE) as usize].int());
self.print_char(46);
self.print_two(self.eqtb[(INT_BASE + DAY_CODE - ACTIVE_BASE) as usize].int());
self.print_char(58);
self.print_two(self.eqtb[(INT_BASE + TIME_CODE - ACTIVE_BASE) as usize].int() / 60);
self.print_two(self.eqtb[(INT_BASE + TIME_CODE - ACTIVE_BASE) as usize].int() % 60);
self.selector = old_setting;
let t9 = self.dvi_ptr as usize;
let t10 = (self.pool_ptr - self.str_start[self.str_ptr as usize]) as u8;
self.dvi_buf[t9] = t10;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
for t11 in self.str_start[self.str_ptr as usize]..=self.pool_ptr - 1 { s = t11;
let t12 = self.dvi_ptr as usize;
let t13 = self.str_pool[s as usize];
self.dvi_buf[t12] = t13;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
}
self.pool_ptr = self.str_start[self.str_ptr as usize];
}
page_loc = self.dvi_offset + self.dvi_ptr;
let t14 = self.dvi_ptr as usize;
let t15 = (BOP) as u8;
self.dvi_buf[t14] = t15;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
for t16 in 0..=9 { k = t16;
self.dvi_four(self.eqtb[(COUNT_BASE + k - ACTIVE_BASE) as usize].int());
}
self.dvi_four(self.last_bop);
self.last_bop = page_loc;
if self.ltx_on {
self.ltx_begin_page();
}
self.cur_v = self.mem[(p + HEIGHT_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + V_OFFSET_CODE - ACTIVE_BASE) as usize].int();
self.temp_ptr = p;
if self.mem[p as usize].b0() == VLIST_NODE {
self.vlist_out();
} else {
self.hlist_out();
}
let t17 = self.dvi_ptr as usize;
let t18 = (EOP) as u8;
self.dvi_buf[t17] = t18;
self.dvi_ptr = self.dvi_ptr + 1;
if self.dvi_ptr == self.dvi_limit {
self.dvi_swap();
}
self.total_pages = self.total_pages + 1;
self.cur_s = -1;
}
if self.ltx_on {
self.ltx_ship_page(p);
}
if self.etex_mode == 1 {
if self.lr_problems > 0 {
self.print_ln();
self.print_nl(1367);
self.print_int(self.lr_problems / 10000);
self.print(1368);
self.print_int(self.lr_problems % 10000);
self.print(1369);
self.lr_problems = 0;
self.print_char(41);
self.print_ln();
}
if (self.lr_ptr != 0) || (self.cur_dir != LEFT_TO_RIGHT) {
self.confusion(1371);
}
}
if self.eqtb[(INT_BASE + TRACING_OUTPUT_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.print_char(93);
}
self.dead_cycles = 0;
self.flush_terminal();
if self.eqtb[(INT_BASE + TRACING_STATS_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.print_nl(841);
self.print_int(self.var_used);
self.print_char(38);
self.print_int(self.dyn_used);
self.print_char(59);
}
self.flush_node_list(p);
if self.eqtb[(INT_BASE + TRACING_STATS_CODE - ACTIVE_BASE) as usize].int() > 1 {
self.print(842);
self.print_int(self.var_used);
self.print_char(38);
self.print_int(self.dyn_used);
self.print(843);
self.print_int((self.hi_mem_min - self.lo_mem_max) - 1);
self.print_ln();
}
}

pub fn scan_spec(&mut self, mut c: i32, mut three_codes: bool) {
let mut s: i32 = Default::default();
let mut spec_code: i32 = Default::default();
if three_codes {
s = self.save_stack[(self.save_ptr + 0) as usize].int();
}
'found_on1: {
if self.scan_keyword(853) {
spec_code = EXACTLY;
} else {
if self.scan_keyword(854) {
spec_code = ADDITIONAL;
} else {
spec_code = ADDITIONAL;
self.cur_val = 0;
break 'found_on1;
}
}
self.scan_dimen(false, false, false);
}
if three_codes {
let t2 = (self.save_ptr + 0) as usize;
self.save_stack[t2].set_int(s);
self.save_ptr = self.save_ptr + 1;
}
let t3 = (self.save_ptr + 0) as usize;
self.save_stack[t3].set_int(spec_code);
let t4 = (self.save_ptr + 1) as usize;
let t5 = self.cur_val;
self.save_stack[t4].set_int(t5);
self.save_ptr = self.save_ptr + 2;
self.new_save_level(c);
self.scan_left_brace();
}

pub fn hpack(&mut self, mut p: i32, mut w: i32, mut m: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut q: i32 = Default::default();
let mut h: i32 = Default::default();
let mut d: i32 = Default::default();
let mut x: i32 = Default::default();
let mut s: i32 = Default::default();
let mut g: i32 = Default::default();
let mut o: i32 = Default::default();
let mut f: i32 = Default::default();
let mut i: Word = Default::default();
let mut hd: i32 = Default::default();
let mut state1 = 0; 'go1: loop { match state1 {
0 => {
self.last_badness = 0;
r = self.get_node(BOX_NODE_SIZE);
self.mem[r as usize].set_b0(HLIST_NODE);
self.mem[r as usize].set_b1(MIN_QUARTERWORD);
self.mem[(r + 4) as usize].set_int(0);
q = r + LIST_OFFSET;
self.mem[q as usize].set_rh(p);
h = 0;
d = 0;
x = 0;
self.total_stretch[(NORMAL - NORMAL) as usize] = 0;
self.total_shrink[(NORMAL - NORMAL) as usize] = 0;
self.total_stretch[(FIL - NORMAL) as usize] = 0;
self.total_shrink[(FIL - NORMAL) as usize] = 0;
self.total_stretch[(FILL - NORMAL) as usize] = 0;
self.total_shrink[(FILL - NORMAL) as usize] = 0;
self.total_stretch[(FILLL - NORMAL) as usize] = 0;
self.total_shrink[(FILLL - NORMAL) as usize] = 0;
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.temp_ptr = self.get_avail();
let t14 = self.temp_ptr as usize;
self.mem[t14].set_lh(BEFORE);
let t15 = self.temp_ptr as usize;
let t16 = self.lr_ptr;
self.mem[t15].set_rh(t16);
self.lr_ptr = self.temp_ptr;
}
while p != 0 {
'reswitch_again17: loop {
while p >= self.hi_mem_min {
f = self.mem[p as usize].b0();
i = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[p as usize].b1()) as usize];
hd = i.b1() - MIN_QUARTERWORD;
x = x + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + i.b0()) as usize].int();
s = self.font_info[(self.height_base[(f - FONT_BASE) as usize] + (hd / 16)) as usize].int();
if s > h {
h = s;
}
s = self.font_info[(self.depth_base[(f - FONT_BASE) as usize] + (hd % 16)) as usize].int();
if s > d {
d = s;
}
p = self.mem[p as usize].rh();
}
if p != 0 {
match self.mem[p as usize].b0() {
0 | 1 | 2 | 13 => { // hlist_node, vlist_node, rule_node, unset_node
x = x + self.mem[(p + WIDTH_OFFSET) as usize].int();
if self.mem[p as usize].b0() >= RULE_NODE {
s = 0;
} else {
s = self.mem[(p + 4) as usize].int();
}
if (self.mem[(p + HEIGHT_OFFSET) as usize].int() - s) > h {
h = self.mem[(p + HEIGHT_OFFSET) as usize].int() - s;
}
if (self.mem[(p + DEPTH_OFFSET) as usize].int() + s) > d {
d = self.mem[(p + DEPTH_OFFSET) as usize].int() + s;
}
}
3 | 4 | 5 => { // ins_node, mark_node, adjust_node
if self.adjust_tail != 0 {
while self.mem[q as usize].rh() != p {
q = self.mem[q as usize].rh();
}
if self.mem[p as usize].b0() == ADJUST_NODE {
let t18 = self.adjust_tail as usize;
let t19 = self.mem[(p + 1) as usize].int();
self.mem[t18].set_rh(t19);
while self.mem[self.adjust_tail as usize].rh() != 0 {
self.adjust_tail = self.mem[self.adjust_tail as usize].rh();
}
p = self.mem[p as usize].rh();
self.free_node(self.mem[q as usize].rh(), SMALL_NODE_SIZE);
} else {
let t20 = self.adjust_tail as usize;
self.mem[t20].set_rh(p);
self.adjust_tail = p;
p = self.mem[p as usize].rh();
}
self.mem[q as usize].set_rh(p);
p = q;
}
}
8 => { // whatsit_node
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
x = x + self.mem[(p + WIDTH_OFFSET) as usize].int();
if self.mem[(p + HEIGHT_OFFSET) as usize].int() > h {
h = self.mem[(p + HEIGHT_OFFSET) as usize].int();
}
if self.mem[(p + DEPTH_OFFSET) as usize].int() > d {
d = self.mem[(p + DEPTH_OFFSET) as usize].int();
}
}
}
10 => { // glue_node
g = self.mem[(p + 1) as usize].lh();
x = x + self.mem[(g + WIDTH_OFFSET) as usize].int();
o = self.mem[g as usize].b0();
let t22 = (o - NORMAL) as usize;
let t23 = self.total_stretch[(o - NORMAL) as usize] + self.mem[(g + 2) as usize].int();
self.total_stretch[t22] = t23;
o = self.mem[g as usize].b1();
let t24 = (o - NORMAL) as usize;
let t25 = self.total_shrink[(o - NORMAL) as usize] + self.mem[(g + 3) as usize].int();
self.total_shrink[t24] = t25;
if self.mem[p as usize].b1() >= A_LEADERS {
g = self.mem[(p + 1) as usize].rh();
if self.mem[(g + HEIGHT_OFFSET) as usize].int() > h {
h = self.mem[(g + HEIGHT_OFFSET) as usize].int();
}
if self.mem[(g + DEPTH_OFFSET) as usize].int() > d {
d = self.mem[(g + DEPTH_OFFSET) as usize].int();
}
}
}
11 => { // kern_node
x = x + self.mem[(p + WIDTH_OFFSET) as usize].int();
}
9 => { // math_node
x = x + self.mem[(p + WIDTH_OFFSET) as usize].int();
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
if (self.mem[p as usize].b1() & 1 != 0) {
if self.mem[self.lr_ptr as usize].lh() == ((L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE) {
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t26 = self.temp_ptr as usize;
let t27 = self.avail;
self.mem[t26].set_rh(t27);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
} else {
self.lr_problems = self.lr_problems + 1;
self.mem[p as usize].set_b0(KERN_NODE);
self.mem[p as usize].set_b1(EXPLICIT);
}
} else {
self.temp_ptr = self.get_avail();
let t30 = self.temp_ptr as usize;
let t31 = (L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t30].set_lh(t31);
let t32 = self.temp_ptr as usize;
let t33 = self.lr_ptr;
self.mem[t32].set_rh(t33);
self.lr_ptr = self.temp_ptr;
}
}
}
6 => { // ligature_node
let t34 = (self.size.mem_top - 12) as usize;
let t35 = self.mem[(p + 1) as usize];
self.mem[t34] = t35;
let t36 = (self.size.mem_top - 12) as usize;
let t37 = self.mem[p as usize].rh();
self.mem[t36].set_rh(t37);
p = self.size.mem_top - 12;
continue 'reswitch_again17;
}
_ => {
}
}
p = self.mem[p as usize].rh();
}
break; }
}
if self.adjust_tail != 0 {
let t38 = self.adjust_tail as usize;
self.mem[t38].set_rh(0);
}
self.mem[(r + HEIGHT_OFFSET) as usize].set_int(h);
self.mem[(r + DEPTH_OFFSET) as usize].set_int(d);
if m == ADDITIONAL {
w = x + w;
}
self.mem[(r + WIDTH_OFFSET) as usize].set_int(w);
x = w - x;
if x == 0 {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + LIST_OFFSET) as usize].set_b1(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
{ state1 = 2; continue 'go1; };
} else {
if x > 0 {
if self.total_stretch[(FILLL - NORMAL) as usize] != 0 {
o = FILLL;
} else {
if self.total_stretch[(FILL - NORMAL) as usize] != 0 {
o = FILL;
} else {
if self.total_stretch[(FIL - NORMAL) as usize] != 0 {
o = FIL;
} else {
o = NORMAL;
}
}
}
self.mem[(r + LIST_OFFSET) as usize].set_b1(o);
self.mem[(r + LIST_OFFSET) as usize].set_b0(STRETCHING);
if self.total_stretch[(o - NORMAL) as usize] != 0 {
let t47 = (r + GLUE_OFFSET) as usize;
let t48 = f64::from(x) / f64::from(self.total_stretch[(o - NORMAL) as usize]);
self.mem[t47].set_gr(t48);
} else {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
}
if o == NORMAL {
if self.mem[(r + LIST_OFFSET) as usize].rh() != 0 {
self.last_badness = self.badness(x, self.total_stretch[(NORMAL - NORMAL) as usize]);
if self.last_badness > self.eqtb[(INT_BASE + HBADNESS_CODE - ACTIVE_BASE) as usize].int() {
self.print_ln();
if self.last_badness > 100 {
self.print_nl(855);
} else {
self.print_nl(856);
}
self.print(857);
self.print_int(self.last_badness);
{ state1 = 1; continue 'go1; };
}
}
}
{ state1 = 2; continue 'go1; };
} else {
if self.total_shrink[(FILLL - NORMAL) as usize] != 0 {
o = FILLL;
} else {
if self.total_shrink[(FILL - NORMAL) as usize] != 0 {
o = FILL;
} else {
if self.total_shrink[(FIL - NORMAL) as usize] != 0 {
o = FIL;
} else {
o = NORMAL;
}
}
}
self.mem[(r + LIST_OFFSET) as usize].set_b1(o);
self.mem[(r + LIST_OFFSET) as usize].set_b0(SHRINKING);
if self.total_shrink[(o - NORMAL) as usize] != 0 {
let t53 = (r + GLUE_OFFSET) as usize;
let t54 = f64::from(-x) / f64::from(self.total_shrink[(o - NORMAL) as usize]);
self.mem[t53].set_gr(t54);
} else {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
}
if ((self.total_shrink[(o - NORMAL) as usize] < (-x)) && (o == NORMAL)) && (self.mem[(r + LIST_OFFSET) as usize].rh() != 0) {
self.last_badness = 1000000;
self.mem[(r + GLUE_OFFSET) as usize].set_gr(1.0);
if (((-x) - self.total_shrink[(NORMAL - NORMAL) as usize]) > self.eqtb[(DIMEN_BASE + HFUZZ_CODE - ACTIVE_BASE) as usize].int()) || (self.eqtb[(INT_BASE + HBADNESS_CODE - ACTIVE_BASE) as usize].int() < 100) {
if (self.eqtb[(DIMEN_BASE + OVERFULL_RULE_CODE - ACTIVE_BASE) as usize].int() > 0) && (((-x) - self.total_shrink[(NORMAL - NORMAL) as usize]) > self.eqtb[(DIMEN_BASE + HFUZZ_CODE - ACTIVE_BASE) as usize].int()) {
while self.mem[q as usize].rh() != 0 {
q = self.mem[q as usize].rh();
}
let t58 = self.new_rule();
let t59 = q as usize;
self.mem[t59].set_rh(t58);
let t60 = (self.mem[q as usize].rh() + WIDTH_OFFSET) as usize;
let t61 = self.eqtb[(DIMEN_BASE + OVERFULL_RULE_CODE - ACTIVE_BASE) as usize].int();
self.mem[t60].set_int(t61);
}
self.print_ln();
self.print_nl(863);
self.print_scaled((-x) - self.total_shrink[(NORMAL - NORMAL) as usize]);
self.print(864);
{ state1 = 1; continue 'go1; };
}
} else {
if o == NORMAL {
if self.mem[(r + LIST_OFFSET) as usize].rh() != 0 {
self.last_badness = self.badness(-x, self.total_shrink[(NORMAL - NORMAL) as usize]);
if self.last_badness > self.eqtb[(INT_BASE + HBADNESS_CODE - ACTIVE_BASE) as usize].int() {
self.print_ln();
self.print_nl(865);
self.print_int(self.last_badness);
{ state1 = 1; continue 'go1; };
}
}
}
}
{ state1 = 2; continue 'go1; };
}
}
state1 = 1; }
1 => {
if self.output_active {
self.print(858);
} else {
if self.pack_begin_line != 0 {
if self.pack_begin_line > 0 {
self.print(859);
} else {
self.print(860);
}
self.print_int(self.pack_begin_line.abs());
self.print(861);
} else {
self.print(862);
}
self.print_int(self.line);
}
self.print_ln();
self.font_in_short_display = FONT_BASE;
self.short_display(self.mem[(r + LIST_OFFSET) as usize].rh());
self.print_ln();
self.begin_diagnostic();
self.show_box(r);
self.end_diagnostic(true);
state1 = 2; }
_ => {
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.mem[self.lr_ptr as usize].lh() != BEFORE {
while self.mem[q as usize].rh() != 0 {
q = self.mem[q as usize].rh();
}
loop {
self.temp_ptr = q;
q = self.new_math(0, self.mem[self.lr_ptr as usize].lh());
let t62 = self.temp_ptr as usize;
self.mem[t62].set_rh(q);
self.lr_problems = self.lr_problems + 10000;
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t63 = self.temp_ptr as usize;
let t64 = self.avail;
self.mem[t63].set_rh(t64);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
if self.mem[self.lr_ptr as usize].lh() == BEFORE { break; } }
}
if self.lr_problems > 0 {
self.print_ln();
self.print_nl(1367);
self.print_int(self.lr_problems / 10000);
self.print(1368);
self.print_int(self.lr_problems % 10000);
self.print(1369);
self.lr_problems = 0;
{ state1 = 1; continue 'go1; };
}
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t65 = self.temp_ptr as usize;
let t66 = self.avail;
self.mem[t65].set_rh(t66);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
if self.lr_ptr != 0 {
self.confusion(1366);
}
}
result = r;
break; }
} }
result }

pub fn vpackage(&mut self, mut p: i32, mut h: i32, mut m: i32, mut l: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut w: i32 = Default::default();
let mut d: i32 = Default::default();
let mut x: i32 = Default::default();
let mut s: i32 = Default::default();
let mut g: i32 = Default::default();
let mut o: i32 = Default::default();
self.last_badness = 0;
r = self.get_node(BOX_NODE_SIZE);
self.mem[r as usize].set_b0(VLIST_NODE);
self.mem[r as usize].set_b1(MIN_QUARTERWORD);
self.mem[(r + 4) as usize].set_int(0);
self.mem[(r + LIST_OFFSET) as usize].set_rh(p);
w = 0;
d = 0;
x = 0;
self.total_stretch[(NORMAL - NORMAL) as usize] = 0;
self.total_shrink[(NORMAL - NORMAL) as usize] = 0;
self.total_stretch[(FIL - NORMAL) as usize] = 0;
self.total_shrink[(FIL - NORMAL) as usize] = 0;
self.total_stretch[(FILL - NORMAL) as usize] = 0;
self.total_shrink[(FILL - NORMAL) as usize] = 0;
self.total_stretch[(FILLL - NORMAL) as usize] = 0;
self.total_shrink[(FILLL - NORMAL) as usize] = 0;
while p != 0 {
if p >= self.hi_mem_min {
self.confusion(866);
} else {
match self.mem[p as usize].b0() {
0 | 1 | 2 | 13 => { // hlist_node, vlist_node, rule_node, unset_node
x = (x + d) + self.mem[(p + HEIGHT_OFFSET) as usize].int();
d = self.mem[(p + DEPTH_OFFSET) as usize].int();
if self.mem[p as usize].b0() >= RULE_NODE {
s = 0;
} else {
s = self.mem[(p + 4) as usize].int();
}
if (self.mem[(p + WIDTH_OFFSET) as usize].int() + s) > w {
w = self.mem[(p + WIDTH_OFFSET) as usize].int() + s;
}
}
8 => { // whatsit_node
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
x = (x + d) + self.mem[(p + HEIGHT_OFFSET) as usize].int();
d = self.mem[(p + DEPTH_OFFSET) as usize].int();
if self.mem[(p + WIDTH_OFFSET) as usize].int() > w {
w = self.mem[(p + WIDTH_OFFSET) as usize].int();
}
}
}
10 => { // glue_node
x = x + d;
d = 0;
g = self.mem[(p + 1) as usize].lh();
x = x + self.mem[(g + WIDTH_OFFSET) as usize].int();
o = self.mem[g as usize].b0();
let t14 = (o - NORMAL) as usize;
let t15 = self.total_stretch[(o - NORMAL) as usize] + self.mem[(g + 2) as usize].int();
self.total_stretch[t14] = t15;
o = self.mem[g as usize].b1();
let t16 = (o - NORMAL) as usize;
let t17 = self.total_shrink[(o - NORMAL) as usize] + self.mem[(g + 3) as usize].int();
self.total_shrink[t16] = t17;
if self.mem[p as usize].b1() >= A_LEADERS {
g = self.mem[(p + 1) as usize].rh();
if self.mem[(g + WIDTH_OFFSET) as usize].int() > w {
w = self.mem[(g + WIDTH_OFFSET) as usize].int();
}
}
}
11 => { // kern_node
x = (x + d) + self.mem[(p + WIDTH_OFFSET) as usize].int();
d = 0;
}
_ => {
}
}
}
p = self.mem[p as usize].rh();
}
self.mem[(r + WIDTH_OFFSET) as usize].set_int(w);
if d > l {
x = (x + d) - l;
self.mem[(r + DEPTH_OFFSET) as usize].set_int(l);
} else {
self.mem[(r + DEPTH_OFFSET) as usize].set_int(d);
}
if m == ADDITIONAL {
h = x + h;
}
self.mem[(r + HEIGHT_OFFSET) as usize].set_int(h);
x = h - x;
'exit_on1: {
'common_ending_on1: {
if x == 0 {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + LIST_OFFSET) as usize].set_b1(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
break 'exit_on1;
} else {
if x > 0 {
if self.total_stretch[(FILLL - NORMAL) as usize] != 0 {
o = FILLL;
} else {
if self.total_stretch[(FILL - NORMAL) as usize] != 0 {
o = FILL;
} else {
if self.total_stretch[(FIL - NORMAL) as usize] != 0 {
o = FIL;
} else {
o = NORMAL;
}
}
}
self.mem[(r + LIST_OFFSET) as usize].set_b1(o);
self.mem[(r + LIST_OFFSET) as usize].set_b0(STRETCHING);
if self.total_stretch[(o - NORMAL) as usize] != 0 {
let t27 = (r + GLUE_OFFSET) as usize;
let t28 = f64::from(x) / f64::from(self.total_stretch[(o - NORMAL) as usize]);
self.mem[t27].set_gr(t28);
} else {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
}
if o == NORMAL {
if self.mem[(r + LIST_OFFSET) as usize].rh() != 0 {
self.last_badness = self.badness(x, self.total_stretch[(NORMAL - NORMAL) as usize]);
if self.last_badness > self.eqtb[(INT_BASE + VBADNESS_CODE - ACTIVE_BASE) as usize].int() {
self.print_ln();
if self.last_badness > 100 {
self.print_nl(855);
} else {
self.print_nl(856);
}
self.print(867);
self.print_int(self.last_badness);
break 'common_ending_on1;
}
}
}
break 'exit_on1;
} else {
if self.total_shrink[(FILLL - NORMAL) as usize] != 0 {
o = FILLL;
} else {
if self.total_shrink[(FILL - NORMAL) as usize] != 0 {
o = FILL;
} else {
if self.total_shrink[(FIL - NORMAL) as usize] != 0 {
o = FIL;
} else {
o = NORMAL;
}
}
}
self.mem[(r + LIST_OFFSET) as usize].set_b1(o);
self.mem[(r + LIST_OFFSET) as usize].set_b0(SHRINKING);
if self.total_shrink[(o - NORMAL) as usize] != 0 {
let t33 = (r + GLUE_OFFSET) as usize;
let t34 = f64::from(-x) / f64::from(self.total_shrink[(o - NORMAL) as usize]);
self.mem[t33].set_gr(t34);
} else {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
}
if ((self.total_shrink[(o - NORMAL) as usize] < (-x)) && (o == NORMAL)) && (self.mem[(r + LIST_OFFSET) as usize].rh() != 0) {
self.last_badness = 1000000;
self.mem[(r + GLUE_OFFSET) as usize].set_gr(1.0);
if (((-x) - self.total_shrink[(NORMAL - NORMAL) as usize]) > self.eqtb[(DIMEN_BASE + VFUZZ_CODE - ACTIVE_BASE) as usize].int()) || (self.eqtb[(INT_BASE + VBADNESS_CODE - ACTIVE_BASE) as usize].int() < 100) {
self.print_ln();
self.print_nl(868);
self.print_scaled((-x) - self.total_shrink[(NORMAL - NORMAL) as usize]);
self.print(869);
break 'common_ending_on1;
}
} else {
if o == NORMAL {
if self.mem[(r + LIST_OFFSET) as usize].rh() != 0 {
self.last_badness = self.badness(-x, self.total_shrink[(NORMAL - NORMAL) as usize]);
if self.last_badness > self.eqtb[(INT_BASE + VBADNESS_CODE - ACTIVE_BASE) as usize].int() {
self.print_ln();
self.print_nl(870);
self.print_int(self.last_badness);
break 'common_ending_on1;
}
}
}
}
break 'exit_on1;
}
}
}
if self.output_active {
self.print(858);
} else {
if self.pack_begin_line != 0 {
self.print(860);
self.print_int(self.pack_begin_line.abs());
self.print(861);
} else {
self.print(862);
}
self.print_int(self.line);
self.print_ln();
}
self.begin_diagnostic();
self.show_box(r);
self.end_diagnostic(true);
}
result = r;
result }

pub fn append_to_vlist(&mut self, mut b: i32) {
let mut d: i32 = Default::default();
let mut p: i32 = Default::default();
if self.cur_list.aux_field.int() > (-65536000) {
d = (self.mem[(self.eqtb[(GLUE_BASE + BASELINE_SKIP_CODE - ACTIVE_BASE) as usize].rh() + WIDTH_OFFSET) as usize].int() - self.cur_list.aux_field.int()) - self.mem[(b + HEIGHT_OFFSET) as usize].int();
if d < self.eqtb[(DIMEN_BASE + LINE_SKIP_LIMIT_CODE - ACTIVE_BASE) as usize].int() {
p = self.new_param_glue(LINE_SKIP_CODE);
} else {
p = self.new_skip_param(BASELINE_SKIP_CODE);
let t1 = (self.temp_ptr + WIDTH_OFFSET) as usize;
self.mem[t1].set_int(d);
}
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(p);
self.cur_list.tail_field = p;
}
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(b);
self.cur_list.tail_field = b;
self.cur_list.aux_field.set_int(self.mem[(b + DEPTH_OFFSET) as usize].int());
}

pub fn new_noad(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(NOAD_SIZE);
self.mem[p as usize].set_b0(ORD_NOAD);
self.mem[p as usize].set_b1(NORMAL);
let t3 = (p + 1) as usize;
let t4 = self.empty_field;
self.mem[t3] = t4;
let t5 = (p + 3) as usize;
let t6 = self.empty_field;
self.mem[t5] = t6;
let t7 = (p + 2) as usize;
let t8 = self.empty_field;
self.mem[t7] = t8;
result = p;
result }

pub fn new_style(&mut self, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(STYLE_NODE_SIZE);
self.mem[p as usize].set_b0(STYLE_NODE);
self.mem[p as usize].set_b1(s);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(0);
self.mem[(p + DEPTH_OFFSET) as usize].set_int(0);
result = p;
result }

pub fn new_choice(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(STYLE_NODE_SIZE);
self.mem[p as usize].set_b0(CHOICE_NODE);
self.mem[p as usize].set_b1(0);
self.mem[(p + 1) as usize].set_lh(0);
self.mem[(p + 1) as usize].set_rh(0);
self.mem[(p + 2) as usize].set_lh(0);
self.mem[(p + 2) as usize].set_rh(0);
result = p;
result }

pub fn fraction_rule(&mut self, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.new_rule();
self.mem[(p + HEIGHT_OFFSET) as usize].set_int(t);
self.mem[(p + DEPTH_OFFSET) as usize].set_int(0);
result = p;
result }

pub fn overbar(&mut self, mut b: i32, mut k: i32, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
p = self.new_kern(k);
self.mem[p as usize].set_rh(b);
q = self.fraction_rule(t);
self.mem[q as usize].set_rh(p);
p = self.new_kern(t);
self.mem[p as usize].set_rh(q);
result = self.vpackage(p, 0, ADDITIONAL, 1073741823);
result }

pub fn char_box(&mut self, mut f: i32, mut c: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: Word = Default::default();
let mut hd: i32 = Default::default();
let mut b: i32 = Default::default();
let mut p: i32 = Default::default();
q = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + c) as usize];
hd = q.b1() - MIN_QUARTERWORD;
b = self.new_null_box();
let t1 = (b + WIDTH_OFFSET) as usize;
let t2 = self.font_info[(self.width_base[(f - FONT_BASE) as usize] + q.b0()) as usize].int() + self.font_info[(self.italic_base[(f - FONT_BASE) as usize] + ((q.b2() - MIN_QUARTERWORD) / 4)) as usize].int();
self.mem[t1].set_int(t2);
let t3 = (b + HEIGHT_OFFSET) as usize;
let t4 = self.font_info[(self.height_base[(f - FONT_BASE) as usize] + (hd / 16)) as usize].int();
self.mem[t3].set_int(t4);
let t5 = (b + DEPTH_OFFSET) as usize;
let t6 = self.font_info[(self.depth_base[(f - FONT_BASE) as usize] + (hd % 16)) as usize].int();
self.mem[t5].set_int(t6);
p = self.get_avail();
let t7 = p as usize;
self.mem[t7].set_b1(c);
let t8 = p as usize;
self.mem[t8].set_b0(f);
self.mem[(b + LIST_OFFSET) as usize].set_rh(p);
result = b;
result }

pub fn stack_into_box(&mut self, mut b: i32, mut f: i32, mut c: i32) {
let mut p: i32 = Default::default();
p = self.char_box(f, c);
let t1 = p as usize;
let t2 = self.mem[(b + LIST_OFFSET) as usize].rh();
self.mem[t1].set_rh(t2);
self.mem[(b + LIST_OFFSET) as usize].set_rh(p);
let t4 = (b + HEIGHT_OFFSET) as usize;
let t5 = self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t4].set_int(t5);
}

pub fn height_plus_depth(&mut self, mut f: i32, mut c: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: Word = Default::default();
let mut hd: i32 = Default::default();
q = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + c) as usize];
hd = q.b1() - MIN_QUARTERWORD;
result = self.font_info[(self.height_base[(f - FONT_BASE) as usize] + (hd / 16)) as usize].int() + self.font_info[(self.depth_base[(f - FONT_BASE) as usize] + (hd % 16)) as usize].int();
result }

pub fn var_delimiter(&mut self, mut d: i32, mut s: i32, mut v: i32) -> i32 {
let mut result: i32 = Default::default();
let mut b: i32 = Default::default();
let mut f: i32 = Default::default();
let mut g: i32 = Default::default();
let mut c: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut u: i32 = Default::default();
let mut w: i32 = Default::default();
let mut q: Word = Default::default();
let mut hd: i32 = Default::default();
let mut r: Word = Default::default();
let mut z: i32 = Default::default();
let mut large_attempt: bool = Default::default();
f = FONT_BASE;
w = 0;
large_attempt = false;
z = self.mem[d as usize].b0();
x = self.mem[d as usize].b1();
'found_on1: {
loop {
if (z != 0) || (x != MIN_QUARTERWORD) {
z = (z + s) + 16;
loop {
z = z - 16;
g = self.eqtb[(MATH_FONT_BASE + z - ACTIVE_BASE) as usize].rh();
if g != FONT_BASE {
y = x;
if ((y - MIN_QUARTERWORD) >= i32::from(self.font_bc[(g - FONT_BASE) as usize])) && ((y - MIN_QUARTERWORD) <= i32::from(self.font_ec[(g - FONT_BASE) as usize])) {
'continue_again2: loop {
q = self.font_info[(self.char_base[(g - FONT_BASE) as usize] + y) as usize];
if q.b0() > MIN_QUARTERWORD {
if ((q.b2() - MIN_QUARTERWORD) % 4) == EXT_TAG {
f = g;
c = y;
break 'found_on1;
}
hd = q.b1() - MIN_QUARTERWORD;
u = self.font_info[(self.height_base[(g - FONT_BASE) as usize] + (hd / 16)) as usize].int() + self.font_info[(self.depth_base[(g - FONT_BASE) as usize] + (hd % 16)) as usize].int();
if u > w {
f = g;
c = y;
w = u;
if u >= v {
break 'found_on1;
}
}
if ((q.b2() - MIN_QUARTERWORD) % 4) == LIST_TAG {
y = q.b3();
continue 'continue_again2;
}
}
break; }
}
}
if z < 16 { break; } }
}
if large_attempt {
break 'found_on1;
}
large_attempt = true;
z = self.mem[d as usize].b2();
x = self.mem[d as usize].b3();
}
}
if f != FONT_BASE {
if ((q.b2() - MIN_QUARTERWORD) % 4) == EXT_TAG {
b = self.new_null_box();
self.mem[b as usize].set_b0(VLIST_NODE);
r = self.font_info[(self.exten_base[(f - FONT_BASE) as usize] + q.b3()) as usize];
c = r.b3();
u = self.height_plus_depth(f, c);
w = 0;
q = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + c) as usize];
let t4 = (b + WIDTH_OFFSET) as usize;
let t5 = self.font_info[(self.width_base[(f - FONT_BASE) as usize] + q.b0()) as usize].int() + self.font_info[(self.italic_base[(f - FONT_BASE) as usize] + ((q.b2() - MIN_QUARTERWORD) / 4)) as usize].int();
self.mem[t4].set_int(t5);
c = r.b2();
if c != MIN_QUARTERWORD {
w = w + self.height_plus_depth(f, c);
}
c = r.b1();
if c != MIN_QUARTERWORD {
w = w + self.height_plus_depth(f, c);
}
c = r.b0();
if c != MIN_QUARTERWORD {
w = w + self.height_plus_depth(f, c);
}
n = 0;
if u > 0 {
while w < v {
w = w + u;
n = n + 1;
if r.b1() != MIN_QUARTERWORD {
w = w + u;
}
}
}
c = r.b2();
if c != MIN_QUARTERWORD {
self.stack_into_box(b, f, c);
}
c = r.b3();
for t6 in 1..=n { m = t6;
self.stack_into_box(b, f, c);
}
c = r.b1();
if c != MIN_QUARTERWORD {
self.stack_into_box(b, f, c);
c = r.b3();
for t7 in 1..=n { m = t7;
self.stack_into_box(b, f, c);
}
}
c = r.b0();
if c != MIN_QUARTERWORD {
self.stack_into_box(b, f, c);
}
let t8 = (b + DEPTH_OFFSET) as usize;
let t9 = w - self.mem[(b + HEIGHT_OFFSET) as usize].int();
self.mem[t8].set_int(t9);
} else {
b = self.char_box(f, c);
}
} else {
b = self.new_null_box();
let t10 = (b + WIDTH_OFFSET) as usize;
let t11 = self.eqtb[(DIMEN_BASE + NULL_DELIMITER_SPACE_CODE - ACTIVE_BASE) as usize].int();
self.mem[t10].set_int(t11);
}
let t12 = self.half(self.mem[(b + HEIGHT_OFFSET) as usize].int() - self.mem[(b + DEPTH_OFFSET) as usize].int()) - self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + s - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
let t13 = (b + 4) as usize;
self.mem[t13].set_int(t12);
result = b;
result }

pub fn rebox(&mut self, mut b: i32, mut w: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut f: i32 = Default::default();
let mut v: i32 = Default::default();
if (self.mem[(b + WIDTH_OFFSET) as usize].int() != w) && (self.mem[(b + LIST_OFFSET) as usize].rh() != 0) {
if self.mem[b as usize].b0() == VLIST_NODE {
b = self.hpack(b, 0, ADDITIONAL);
}
p = self.mem[(b + LIST_OFFSET) as usize].rh();
if (p >= self.hi_mem_min) && (self.mem[p as usize].rh() == 0) {
f = self.mem[p as usize].b0();
v = self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[p as usize].b1()) as usize].b0()) as usize].int();
if v != self.mem[(b + WIDTH_OFFSET) as usize].int() {
let t1 = self.new_kern(self.mem[(b + WIDTH_OFFSET) as usize].int() - v);
let t2 = p as usize;
self.mem[t2].set_rh(t1);
}
}
self.free_node(b, BOX_NODE_SIZE);
b = self.new_glue(((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE);
self.mem[b as usize].set_rh(p);
while self.mem[p as usize].rh() != 0 {
p = self.mem[p as usize].rh();
}
let t4 = self.new_glue(((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE);
let t5 = p as usize;
self.mem[t5].set_rh(t4);
result = self.hpack(b, w, EXACTLY);
} else {
self.mem[(b + WIDTH_OFFSET) as usize].set_int(w);
result = b;
}
result }

pub fn math_glue(&mut self, mut g: i32, mut m: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut n: i32 = Default::default();
let mut f: i32 = Default::default();
n = self.x_over_n(m, 65536);
f = self.remainder;
if f < 0 {
n = n - 1;
f = f + 65536;
}
p = self.get_node(GLUE_SPEC_SIZE);
let t5 = { let t1 = n; let t2 = self.mem[(g + WIDTH_OFFSET) as usize].int(); let t3 = self.xn_over_d(self.mem[(g + WIDTH_OFFSET) as usize].int(), f, 65536); let t4 = 1073741823; self.mult_and_add(t1, t2, t3, t4) };
let t6 = (p + WIDTH_OFFSET) as usize;
self.mem[t6].set_int(t5);
let t7 = p as usize;
let t8 = self.mem[g as usize].b0();
self.mem[t7].set_b0(t8);
if self.mem[p as usize].b0() == NORMAL {
let t13 = { let t9 = n; let t10 = self.mem[(g + 2) as usize].int(); let t11 = self.xn_over_d(self.mem[(g + 2) as usize].int(), f, 65536); let t12 = 1073741823; self.mult_and_add(t9, t10, t11, t12) };
let t14 = (p + 2) as usize;
self.mem[t14].set_int(t13);
} else {
let t15 = (p + 2) as usize;
let t16 = self.mem[(g + 2) as usize].int();
self.mem[t15].set_int(t16);
}
let t17 = p as usize;
let t18 = self.mem[g as usize].b1();
self.mem[t17].set_b1(t18);
if self.mem[p as usize].b1() == NORMAL {
let t23 = { let t19 = n; let t20 = self.mem[(g + 3) as usize].int(); let t21 = self.xn_over_d(self.mem[(g + 3) as usize].int(), f, 65536); let t22 = 1073741823; self.mult_and_add(t19, t20, t21, t22) };
let t24 = (p + 3) as usize;
self.mem[t24].set_int(t23);
} else {
let t25 = (p + 3) as usize;
let t26 = self.mem[(g + 3) as usize].int();
self.mem[t25].set_int(t26);
}
result = p;
result }

pub fn math_kern(&mut self, mut p: i32, mut m: i32) {
let mut n: i32 = Default::default();
let mut f: i32 = Default::default();
if self.mem[p as usize].b1() == MU_GLUE {
n = self.x_over_n(m, 65536);
f = self.remainder;
if f < 0 {
n = n - 1;
f = f + 65536;
}
let t5 = { let t1 = n; let t2 = self.mem[(p + WIDTH_OFFSET) as usize].int(); let t3 = self.xn_over_d(self.mem[(p + WIDTH_OFFSET) as usize].int(), f, 65536); let t4 = 1073741823; self.mult_and_add(t1, t2, t3, t4) };
let t6 = (p + WIDTH_OFFSET) as usize;
self.mem[t6].set_int(t5);
self.mem[p as usize].set_b1(EXPLICIT);
}
}

pub fn flush_math(&mut self) {
self.flush_node_list(self.mem[self.cur_list.head_field as usize].rh());
self.flush_node_list(self.cur_list.aux_field.int());
let t1 = self.cur_list.head_field as usize;
self.mem[t1].set_rh(0);
self.cur_list.tail_field = self.cur_list.head_field;
self.cur_list.aux_field.set_int(0);
}

pub fn mlist_to_hlist(&mut self) {
let mut mlist: i32 = Default::default();
let mut penalties: bool = Default::default();
let mut style: i32 = Default::default();
let mut save_style: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut r_type: i32 = Default::default();
let mut t: i32 = Default::default();
let mut p: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut z: i32 = Default::default();
let mut pen: i32 = Default::default();
let mut s: i32 = Default::default();
let mut max_h: i32 = Default::default();
let mut max_d: i32 = Default::default();
let mut delta: i32 = Default::default();
mlist = self.cur_mlist;
penalties = self.mlist_penalties;
style = self.cur_style;
q = mlist;
r = 0;
r_type = OP_NOAD;
max_h = 0;
max_d = 0;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
while q != 0 {
'done_with_node_on1: {
'done_with_noad_on1: {
'check_dimensions_on1: {
'reswitch_again1: loop {
delta = 0;
match self.mem[q as usize].b0() {
18 => { // bin_noad
match r_type {
18 | 17 | 19 | 20 | 22 | 30 => { // bin_noad, op_noad, rel_noad, open_noad, punct_noad, left_noad
self.mem[q as usize].set_b0(ORD_NOAD);
continue 'reswitch_again1;
}
_ => {
}
}
}
19 | 21 | 22 | 31 => { // rel_noad, close_noad, punct_noad, right_noad
if r_type == BIN_NOAD {
self.mem[r as usize].set_b0(ORD_NOAD);
}
if self.mem[q as usize].b0() == RIGHT_NOAD {
break 'done_with_noad_on1;
}
}
30 => { // left_noad
break 'done_with_noad_on1;
}
25 => { // fraction_noad
self.make_fraction(q);
break 'check_dimensions_on1;
}
17 => { // op_noad
delta = self.make_op(q);
if self.mem[q as usize].b1() == LIMITS {
break 'check_dimensions_on1;
}
}
16 => { // ord_noad
self.make_ord(q);
}
20 | 23 => { // open_noad, inner_noad
}
24 => { // radical_noad
self.make_radical(q);
}
27 => { // over_noad
self.make_over(q);
}
26 => { // under_noad
self.make_under(q);
}
28 => { // accent_noad
self.make_math_accent(q);
}
29 => { // vcenter_noad
self.make_vcenter(q);
}
14 => { // style_node
self.cur_style = self.mem[q as usize].b1();
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
break 'done_with_node_on1;
}
15 => { // choice_node
match self.cur_style / 2 {
0 => { // 0
p = self.mem[(q + 1) as usize].lh();
self.mem[(q + 1) as usize].set_lh(0);
}
1 => { // 1
p = self.mem[(q + 1) as usize].rh();
self.mem[(q + 1) as usize].set_rh(0);
}
2 => { // 2
p = self.mem[(q + 2) as usize].lh();
self.mem[(q + 2) as usize].set_lh(0);
}
3 => { // 3
p = self.mem[(q + 2) as usize].rh();
self.mem[(q + 2) as usize].set_rh(0);
}
_ => {
}
}
self.flush_node_list(self.mem[(q + 1) as usize].lh());
self.flush_node_list(self.mem[(q + 1) as usize].rh());
self.flush_node_list(self.mem[(q + 2) as usize].lh());
self.flush_node_list(self.mem[(q + 2) as usize].rh());
self.mem[q as usize].set_b0(STYLE_NODE);
let t9 = q as usize;
let t10 = self.cur_style;
self.mem[t9].set_b1(t10);
self.mem[(q + WIDTH_OFFSET) as usize].set_int(0);
self.mem[(q + DEPTH_OFFSET) as usize].set_int(0);
if p != 0 {
z = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(p);
while self.mem[p as usize].rh() != 0 {
p = self.mem[p as usize].rh();
}
self.mem[p as usize].set_rh(z);
}
break 'done_with_node_on1;
}
3 | 4 | 5 | 8 | 12 | 7 => { // ins_node, mark_node, adjust_node, whatsit_node, penalty_node, disc_node
break 'done_with_node_on1;
}
2 => { // rule_node
if self.mem[(q + HEIGHT_OFFSET) as usize].int() > max_h {
max_h = self.mem[(q + HEIGHT_OFFSET) as usize].int();
}
if self.mem[(q + DEPTH_OFFSET) as usize].int() > max_d {
max_d = self.mem[(q + DEPTH_OFFSET) as usize].int();
}
break 'done_with_node_on1;
}
10 => { // glue_node
if self.mem[q as usize].b1() == MU_GLUE {
x = self.mem[(q + 1) as usize].lh();
y = self.math_glue(x, self.cur_mu);
self.delete_glue_ref(x);
self.mem[(q + 1) as usize].set_lh(y);
self.mem[q as usize].set_b1(NORMAL);
} else {
if (self.cur_size != TEXT_SIZE) && (self.mem[q as usize].b1() == COND_MATH_GLUE) {
p = self.mem[q as usize].rh();
if p != 0 {
if (self.mem[p as usize].b0() == GLUE_NODE) || (self.mem[p as usize].b0() == KERN_NODE) {
let t17 = q as usize;
let t18 = self.mem[p as usize].rh();
self.mem[t17].set_rh(t18);
self.mem[p as usize].set_rh(0);
self.flush_node_list(p);
}
}
}
}
break 'done_with_node_on1;
}
11 => { // kern_node
self.math_kern(q, self.cur_mu);
break 'done_with_node_on1;
}
_ => {
self.confusion(901);
}
}
break; }
match self.mem[(q + 1) as usize].rh() {
1 | 4 => { // math_char, math_text_char
self.fetch(q + 1);
if self.cur_i.b0() > MIN_QUARTERWORD {
delta = self.font_info[(self.italic_base[(self.cur_f - FONT_BASE) as usize] + ((self.cur_i.b2() - MIN_QUARTERWORD) / 4)) as usize].int();
p = self.new_character(self.cur_f, self.cur_c - MIN_QUARTERWORD);
if (self.mem[(q + 1) as usize].rh() == MATH_TEXT_CHAR) && (self.font_info[(SPACE_CODE + self.param_base[(self.cur_f - FONT_BASE) as usize]) as usize].int() != 0) {
delta = 0;
}
if (self.mem[(q + 3) as usize].rh() == EMPTY) && (delta != 0) {
let t20 = self.new_kern(delta);
let t21 = p as usize;
self.mem[t21].set_rh(t20);
delta = 0;
}
} else {
p = 0;
}
}
0 => { // empty
p = 0;
}
2 => { // sub_box
p = self.mem[(q + 1) as usize].lh();
}
3 => { // sub_mlist
self.cur_mlist = self.mem[(q + 1) as usize].lh();
save_style = self.cur_style;
self.mlist_penalties = false;
self.mlist_to_hlist();
self.cur_style = save_style;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
p = self.hpack(self.mem[(self.size.mem_top - 3) as usize].rh(), 0, ADDITIONAL);
}
_ => {
self.confusion(902);
}
}
self.mem[(q + 1) as usize].set_int(p);
if (self.mem[(q + 3) as usize].rh() == EMPTY) && (self.mem[(q + 2) as usize].rh() == EMPTY) {
break 'check_dimensions_on1;
}
self.make_scripts(q, delta);
}
z = self.hpack(self.mem[(q + 1) as usize].int(), 0, ADDITIONAL);
if self.mem[(z + HEIGHT_OFFSET) as usize].int() > max_h {
max_h = self.mem[(z + HEIGHT_OFFSET) as usize].int();
}
if self.mem[(z + DEPTH_OFFSET) as usize].int() > max_d {
max_d = self.mem[(z + DEPTH_OFFSET) as usize].int();
}
self.free_node(z, BOX_NODE_SIZE);
}
r = q;
r_type = self.mem[r as usize].b0();
if r_type == RIGHT_NOAD {
r_type = LEFT_NOAD;
self.cur_style = style;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
}
}
q = self.mem[q as usize].rh();
}
if r_type == BIN_NOAD {
self.mem[r as usize].set_b0(ORD_NOAD);
}
p = self.size.mem_top - 3;
self.mem[p as usize].set_rh(0);
q = mlist;
r_type = 0;
self.cur_style = style;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
while q != 0 {
t = ORD_NOAD;
s = NOAD_SIZE;
pen = INF_PENALTY;
'done_on25: {
'delete_q_on25: {
match self.mem[q as usize].b0() {
17 | 20 | 21 | 22 | 23 => { // op_noad, open_noad, close_noad, punct_noad, inner_noad
t = self.mem[q as usize].b0();
}
18 => { // bin_noad
t = BIN_NOAD;
pen = self.eqtb[(INT_BASE + BIN_OP_PENALTY_CODE - ACTIVE_BASE) as usize].int();
}
19 => { // rel_noad
t = REL_NOAD;
pen = self.eqtb[(INT_BASE + REL_PENALTY_CODE - ACTIVE_BASE) as usize].int();
}
16 | 29 | 27 | 26 => { // ord_noad, vcenter_noad, over_noad, under_noad
}
24 => { // radical_noad
s = RADICAL_NOAD_SIZE;
}
28 => { // accent_noad
s = ACCENT_NOAD_SIZE;
}
25 => { // fraction_noad
s = FRACTION_NOAD_SIZE;
}
30 | 31 => { // left_noad, right_noad
t = self.make_left_right(q, style, max_d, max_h);
}
14 => { // style_node
self.cur_style = self.mem[q as usize].b1();
s = STYLE_NODE_SIZE;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
break 'delete_q_on25;
}
8 | 12 | 2 | 7 | 5 | 3 | 4 | 10 | 11 => { // whatsit_node, penalty_node, rule_node, disc_node, adjust_node, ins_node, mark_node, glue_node, kern_node
self.mem[p as usize].set_rh(q);
p = q;
q = self.mem[q as usize].rh();
self.mem[p as usize].set_rh(0);
break 'done_on25;
}
_ => {
self.confusion(903);
}
}
if r_type > 0 {
match self.str_pool[(((r_type * 8) + t) + self.magic_offset) as usize] {
48 => { // 48
x = 0;
}
49 => { // 49
if self.cur_style < SCRIPT_STYLE {
x = THIN_MU_SKIP_CODE;
} else {
x = 0;
}
}
50 => { // 50
x = THIN_MU_SKIP_CODE;
}
51 => { // 51
if self.cur_style < SCRIPT_STYLE {
x = MED_MU_SKIP_CODE;
} else {
x = 0;
}
}
52 => { // 52
if self.cur_style < SCRIPT_STYLE {
x = THICK_MU_SKIP_CODE;
} else {
x = 0;
}
}
_ => {
self.confusion(905);
}
}
if x != 0 {
y = self.math_glue(self.eqtb[(GLUE_BASE + x - ACTIVE_BASE) as usize].rh(), self.cur_mu);
z = self.new_glue(y);
self.mem[y as usize].set_rh(0);
self.mem[p as usize].set_rh(z);
p = z;
self.mem[z as usize].set_b1(x + 1);
}
}
if self.mem[(q + 1) as usize].int() != 0 {
let t31 = p as usize;
let t32 = self.mem[(q + 1) as usize].int();
self.mem[t31].set_rh(t32);
loop {
p = self.mem[p as usize].rh();
if self.mem[p as usize].rh() == 0 { break; } }
}
if penalties {
if self.mem[q as usize].rh() != 0 {
if pen < INF_PENALTY {
r_type = self.mem[self.mem[q as usize].rh() as usize].b0();
if r_type != PENALTY_NODE {
if r_type != REL_NOAD {
z = self.new_penalty(pen);
self.mem[p as usize].set_rh(z);
p = z;
}
}
}
}
}
if self.mem[q as usize].b0() == RIGHT_NOAD {
t = OPEN_NOAD;
}
r_type = t;
}
r = q;
q = self.mem[q as usize].rh();
self.free_node(r, s);
}
}
}

pub fn clean_box(&mut self, mut p: i32, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut save_style: i32 = Default::default();
let mut x: i32 = Default::default();
let mut r: i32 = Default::default();
'found_on1: {
match self.mem[p as usize].rh() {
1 => { // math_char
self.cur_mlist = self.new_noad();
let t2 = (self.cur_mlist + 1) as usize;
let t3 = self.mem[p as usize];
self.mem[t2] = t3;
}
2 => { // sub_box
q = self.mem[p as usize].lh();
break 'found_on1;
}
3 => { // sub_mlist
self.cur_mlist = self.mem[p as usize].lh();
}
_ => {
q = self.new_null_box();
break 'found_on1;
}
}
save_style = self.cur_style;
self.cur_style = s;
self.mlist_penalties = false;
self.mlist_to_hlist();
q = self.mem[(self.size.mem_top - 3) as usize].rh();
self.cur_style = save_style;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
}
if (q >= self.hi_mem_min) || (q == 0) {
x = self.hpack(q, 0, ADDITIONAL);
} else {
if ((self.mem[q as usize].rh() == 0) && (self.mem[q as usize].b0() <= VLIST_NODE)) && (self.mem[(q + 4) as usize].int() == 0) {
x = q;
} else {
x = self.hpack(q, 0, ADDITIONAL);
}
}
q = self.mem[(x + LIST_OFFSET) as usize].rh();
if q >= self.hi_mem_min {
r = self.mem[q as usize].rh();
if r != 0 {
if self.mem[r as usize].rh() == 0 {
if !(r >= self.hi_mem_min) {
if self.mem[r as usize].b0() == KERN_NODE {
self.free_node(r, SMALL_NODE_SIZE);
self.mem[q as usize].set_rh(0);
}
}
}
}
}
result = x;
result }

pub fn fetch(&mut self, mut a: i32) {
self.cur_c = self.mem[a as usize].b1();
self.cur_f = self.eqtb[((MATH_FONT_BASE + self.mem[a as usize].b0()) + self.cur_size - ACTIVE_BASE) as usize].rh();
if self.cur_f == FONT_BASE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(339);
self.print_size(self.cur_size);
self.print_char(32);
self.print_int(self.mem[a as usize].b0());
self.print(896);
self.print(self.cur_c - MIN_QUARTERWORD);
self.print_char(41);
self.help_ptr = 4;
self.help_line[3] = 897;
self.help_line[2] = 898;
self.help_line[1] = 899;
self.help_line[0] = 900;
self.error();
self.cur_i = self.null_character;
self.mem[a as usize].set_rh(EMPTY);
} else {
if ((self.cur_c - MIN_QUARTERWORD) >= i32::from(self.font_bc[(self.cur_f - FONT_BASE) as usize])) && ((self.cur_c - MIN_QUARTERWORD) <= i32::from(self.font_ec[(self.cur_f - FONT_BASE) as usize])) {
self.cur_i = self.font_info[(self.char_base[(self.cur_f - FONT_BASE) as usize] + self.cur_c) as usize];
} else {
self.cur_i = self.null_character;
}
if !(self.cur_i.b0() > MIN_QUARTERWORD) {
self.char_warning(self.cur_f, self.cur_c - MIN_QUARTERWORD);
self.mem[a as usize].set_rh(EMPTY);
self.cur_i = self.null_character;
}
}
}

pub fn make_over(&mut self, mut q: i32) {
let t4 = { let t1 = self.clean_box(q + 1, (2 * (self.cur_style / 2)) + CRAMPED); let t2 = 3 * self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(); let t3 = self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(); self.overbar(t1, t2, t3) };
let t5 = (q + 1) as usize;
self.mem[t5].set_lh(t4);
self.mem[(q + 1) as usize].set_rh(SUB_BOX);
}

pub fn make_under(&mut self, mut q: i32) {
let mut p: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut delta: i32 = Default::default();
x = self.clean_box(q + 1, self.cur_style);
p = self.new_kern(3 * self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int());
self.mem[x as usize].set_rh(p);
let t2 = self.fraction_rule(self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int());
let t3 = p as usize;
self.mem[t3].set_rh(t2);
y = self.vpackage(x, 0, ADDITIONAL, 1073741823);
delta = (self.mem[(y + HEIGHT_OFFSET) as usize].int() + self.mem[(y + DEPTH_OFFSET) as usize].int()) + self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
let t4 = (y + HEIGHT_OFFSET) as usize;
let t5 = self.mem[(x + HEIGHT_OFFSET) as usize].int();
self.mem[t4].set_int(t5);
let t6 = (y + DEPTH_OFFSET) as usize;
let t7 = delta - self.mem[(y + HEIGHT_OFFSET) as usize].int();
self.mem[t6].set_int(t7);
self.mem[(q + 1) as usize].set_lh(y);
self.mem[(q + 1) as usize].set_rh(SUB_BOX);
}

pub fn make_vcenter(&mut self, mut q: i32) {
let mut v: i32 = Default::default();
let mut delta: i32 = Default::default();
v = self.mem[(q + 1) as usize].lh();
if self.mem[v as usize].b0() != VLIST_NODE {
self.confusion(543);
}
delta = self.mem[(v + HEIGHT_OFFSET) as usize].int() + self.mem[(v + DEPTH_OFFSET) as usize].int();
let t1 = self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() + self.half(delta);
let t2 = (v + HEIGHT_OFFSET) as usize;
self.mem[t2].set_int(t1);
let t3 = (v + DEPTH_OFFSET) as usize;
let t4 = delta - self.mem[(v + HEIGHT_OFFSET) as usize].int();
self.mem[t3].set_int(t4);
}

pub fn make_radical(&mut self, mut q: i32) {
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut clr: i32 = Default::default();
x = self.clean_box(q + 1, (2 * (self.cur_style / 2)) + CRAMPED);
if self.cur_style < TEXT_STYLE {
clr = self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() + (self.font_info[(5 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int().abs() / 4);
} else {
clr = self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
clr = clr + (clr.abs() / 4);
}
y = self.var_delimiter(q + 4, self.cur_size, ((self.mem[(x + HEIGHT_OFFSET) as usize].int() + self.mem[(x + DEPTH_OFFSET) as usize].int()) + clr) + self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int());
delta = self.mem[(y + DEPTH_OFFSET) as usize].int() - ((self.mem[(x + HEIGHT_OFFSET) as usize].int() + self.mem[(x + DEPTH_OFFSET) as usize].int()) + clr);
if delta > 0 {
clr = clr + self.half(delta);
}
let t1 = (y + 4) as usize;
let t2 = -(self.mem[(x + HEIGHT_OFFSET) as usize].int() + clr);
self.mem[t1].set_int(t2);
let t3 = self.overbar(x, clr, self.mem[(y + HEIGHT_OFFSET) as usize].int());
let t4 = y as usize;
self.mem[t4].set_rh(t3);
let t5 = self.hpack(y, 0, ADDITIONAL);
let t6 = (q + 1) as usize;
self.mem[t6].set_lh(t5);
self.mem[(q + 1) as usize].set_rh(SUB_BOX);
}

pub fn make_math_accent(&mut self, mut q: i32) {
let mut p: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut a: i32 = Default::default();
let mut c: i32 = Default::default();
let mut f: i32 = Default::default();
let mut i: Word = Default::default();
let mut s: i32 = Default::default();
let mut h: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut w: i32 = Default::default();
self.fetch(q + 4);
if self.cur_i.b0() > MIN_QUARTERWORD {
i = self.cur_i;
c = self.cur_c;
f = self.cur_f;
s = 0;
'done1_on1: {
if self.mem[(q + 1) as usize].rh() == MATH_CHAR {
self.fetch(q + 1);
if ((self.cur_i.b2() - MIN_QUARTERWORD) % 4) == LIG_TAG {
a = self.lig_kern_base[(self.cur_f - FONT_BASE) as usize] + self.cur_i.b3();
self.cur_i = self.font_info[a as usize];
if self.cur_i.b0() > (128 + MIN_QUARTERWORD) {
a = (((self.lig_kern_base[(self.cur_f - FONT_BASE) as usize] + (256 * self.cur_i.b2())) + self.cur_i.b3()) + 32768) - (256 * (128 + MIN_QUARTERWORD));
self.cur_i = self.font_info[a as usize];
}
loop {
if (self.cur_i.b1() - MIN_QUARTERWORD) == self.skew_char[(self.cur_f - FONT_BASE) as usize] {
if self.cur_i.b2() >= (128 + MIN_QUARTERWORD) {
if self.cur_i.b0() <= (128 + MIN_QUARTERWORD) {
s = self.font_info[((self.kern_base[(self.cur_f - FONT_BASE) as usize] + (256 * self.cur_i.b2())) + self.cur_i.b3()) as usize].int();
}
}
break 'done1_on1;
}
if self.cur_i.b0() >= (128 + MIN_QUARTERWORD) {
break 'done1_on1;
}
a = ((a + self.cur_i.b0()) - MIN_QUARTERWORD) + 1;
self.cur_i = self.font_info[a as usize];
}
}
}
}
x = self.clean_box(q + 1, (2 * (self.cur_style / 2)) + CRAMPED);
w = self.mem[(x + WIDTH_OFFSET) as usize].int();
h = self.mem[(x + HEIGHT_OFFSET) as usize].int();
'done_on1: {
loop {
if ((i.b2() - MIN_QUARTERWORD) % 4) != LIST_TAG {
break 'done_on1;
}
y = i.b3();
i = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + y) as usize];
if !(i.b0() > MIN_QUARTERWORD) {
break 'done_on1;
}
if self.font_info[(self.width_base[(f - FONT_BASE) as usize] + i.b0()) as usize].int() > w {
break 'done_on1;
}
c = y;
}
}
if h < self.font_info[(X_HEIGHT_CODE + self.param_base[(f - FONT_BASE) as usize]) as usize].int() {
delta = h;
} else {
delta = self.font_info[(X_HEIGHT_CODE + self.param_base[(f - FONT_BASE) as usize]) as usize].int();
}
if (self.mem[(q + 2) as usize].rh() != EMPTY) || (self.mem[(q + 3) as usize].rh() != EMPTY) {
if self.mem[(q + 1) as usize].rh() == MATH_CHAR {
self.flush_node_list(x);
x = self.new_noad();
let t2 = (x + 1) as usize;
let t3 = self.mem[(q + 1) as usize];
self.mem[t2] = t3;
let t4 = (x + 2) as usize;
let t5 = self.mem[(q + 2) as usize];
self.mem[t4] = t5;
let t6 = (x + 3) as usize;
let t7 = self.mem[(q + 3) as usize];
self.mem[t6] = t7;
let t8 = (q + 2) as usize;
let t9 = self.empty_field;
self.mem[t8] = t9;
let t10 = (q + 3) as usize;
let t11 = self.empty_field;
self.mem[t10] = t11;
self.mem[(q + 1) as usize].set_rh(SUB_MLIST);
self.mem[(q + 1) as usize].set_lh(x);
x = self.clean_box(q + 1, self.cur_style);
delta = (delta + self.mem[(x + HEIGHT_OFFSET) as usize].int()) - h;
h = self.mem[(x + HEIGHT_OFFSET) as usize].int();
}
}
y = self.char_box(f, c);
let t14 = s + self.half(w - self.mem[(y + WIDTH_OFFSET) as usize].int());
let t15 = (y + 4) as usize;
self.mem[t15].set_int(t14);
self.mem[(y + WIDTH_OFFSET) as usize].set_int(0);
p = self.new_kern(-delta);
self.mem[p as usize].set_rh(x);
self.mem[y as usize].set_rh(p);
y = self.vpackage(y, 0, ADDITIONAL, 1073741823);
let t19 = (y + WIDTH_OFFSET) as usize;
let t20 = self.mem[(x + WIDTH_OFFSET) as usize].int();
self.mem[t19].set_int(t20);
if self.mem[(y + HEIGHT_OFFSET) as usize].int() < h {
p = self.new_kern(h - self.mem[(y + HEIGHT_OFFSET) as usize].int());
let t21 = p as usize;
let t22 = self.mem[(y + LIST_OFFSET) as usize].rh();
self.mem[t21].set_rh(t22);
self.mem[(y + LIST_OFFSET) as usize].set_rh(p);
self.mem[(y + HEIGHT_OFFSET) as usize].set_int(h);
}
self.mem[(q + 1) as usize].set_lh(y);
self.mem[(q + 1) as usize].set_rh(SUB_BOX);
}
}

pub fn make_fraction(&mut self, mut q: i32) {
let mut p: i32 = Default::default();
let mut v: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut z: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut delta1: i32 = Default::default();
let mut delta2: i32 = Default::default();
let mut shift_up: i32 = Default::default();
let mut shift_down: i32 = Default::default();
let mut clr: i32 = Default::default();
if self.mem[(q + WIDTH_OFFSET) as usize].int() == 1073741824 {
let t1 = (q + WIDTH_OFFSET) as usize;
let t2 = self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
self.mem[t1].set_int(t2);
}
x = self.clean_box(q + 2, (self.cur_style + 2) - (2 * (self.cur_style / 6)));
z = self.clean_box(q + 3, (((2 * (self.cur_style / 2)) + CRAMPED) + 2) - (2 * (self.cur_style / 6)));
if self.mem[(x + WIDTH_OFFSET) as usize].int() < self.mem[(z + WIDTH_OFFSET) as usize].int() {
x = self.rebox(x, self.mem[(z + WIDTH_OFFSET) as usize].int());
} else {
z = self.rebox(z, self.mem[(x + WIDTH_OFFSET) as usize].int());
}
if self.cur_style < TEXT_STYLE {
shift_up = self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
shift_down = self.font_info[(11 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
shift_down = self.font_info[(12 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
if self.mem[(q + WIDTH_OFFSET) as usize].int() != 0 {
shift_up = self.font_info[(9 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
shift_up = self.font_info[(10 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
}
if self.mem[(q + WIDTH_OFFSET) as usize].int() == 0 {
if self.cur_style < TEXT_STYLE {
clr = 7 * self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
clr = 3 * self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
delta = self.half(clr - ((shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int()) - (self.mem[(z + HEIGHT_OFFSET) as usize].int() - shift_down)));
if delta > 0 {
shift_up = shift_up + delta;
shift_down = shift_down + delta;
}
} else {
if self.cur_style < TEXT_STYLE {
clr = 3 * self.mem[(q + WIDTH_OFFSET) as usize].int();
} else {
clr = self.mem[(q + WIDTH_OFFSET) as usize].int();
}
delta = self.half(self.mem[(q + WIDTH_OFFSET) as usize].int());
delta1 = clr - ((shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int()) - (self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() + delta));
delta2 = clr - ((self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() - delta) - (self.mem[(z + HEIGHT_OFFSET) as usize].int() - shift_down));
if delta1 > 0 {
shift_up = shift_up + delta1;
}
if delta2 > 0 {
shift_down = shift_down + delta2;
}
}
v = self.new_null_box();
self.mem[v as usize].set_b0(VLIST_NODE);
let t4 = (v + HEIGHT_OFFSET) as usize;
let t5 = shift_up + self.mem[(x + HEIGHT_OFFSET) as usize].int();
self.mem[t4].set_int(t5);
let t6 = (v + DEPTH_OFFSET) as usize;
let t7 = self.mem[(z + DEPTH_OFFSET) as usize].int() + shift_down;
self.mem[t6].set_int(t7);
let t8 = (v + WIDTH_OFFSET) as usize;
let t9 = self.mem[(x + WIDTH_OFFSET) as usize].int();
self.mem[t8].set_int(t9);
if self.mem[(q + WIDTH_OFFSET) as usize].int() == 0 {
p = self.new_kern((shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int()) - (self.mem[(z + HEIGHT_OFFSET) as usize].int() - shift_down));
self.mem[p as usize].set_rh(z);
} else {
y = self.fraction_rule(self.mem[(q + WIDTH_OFFSET) as usize].int());
p = self.new_kern((self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() - delta) - (self.mem[(z + HEIGHT_OFFSET) as usize].int() - shift_down));
self.mem[y as usize].set_rh(p);
self.mem[p as usize].set_rh(z);
p = self.new_kern((shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int()) - (self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() + delta));
self.mem[p as usize].set_rh(y);
}
self.mem[x as usize].set_rh(p);
self.mem[(v + LIST_OFFSET) as usize].set_rh(x);
if self.cur_style < TEXT_STYLE {
delta = self.font_info[(20 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
delta = self.font_info[(21 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
x = self.var_delimiter(q + 4, self.cur_size, delta);
self.mem[x as usize].set_rh(v);
z = self.var_delimiter(q + 5, self.cur_size, delta);
self.mem[v as usize].set_rh(z);
let t18 = self.hpack(x, 0, ADDITIONAL);
let t19 = (q + 1) as usize;
self.mem[t19].set_int(t18);
}

pub fn make_op(&mut self, mut q: i32) -> i32 {
let mut result: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut p: i32 = Default::default();
let mut v: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut z: i32 = Default::default();
let mut c: i32 = Default::default();
let mut i: Word = Default::default();
let mut shift_up: i32 = Default::default();
let mut shift_down: i32 = Default::default();
if (self.mem[q as usize].b1() == NORMAL) && (self.cur_style < TEXT_STYLE) {
self.mem[q as usize].set_b1(LIMITS);
}
if self.mem[(q + 1) as usize].rh() == MATH_CHAR {
self.fetch(q + 1);
if (self.cur_style < TEXT_STYLE) && (((self.cur_i.b2() - MIN_QUARTERWORD) % 4) == LIST_TAG) {
c = self.cur_i.b3();
i = self.font_info[(self.char_base[(self.cur_f - FONT_BASE) as usize] + c) as usize];
if i.b0() > MIN_QUARTERWORD {
self.cur_c = c;
self.cur_i = i;
let t2 = (q + 1) as usize;
self.mem[t2].set_b1(c);
}
}
delta = self.font_info[(self.italic_base[(self.cur_f - FONT_BASE) as usize] + ((self.cur_i.b2() - MIN_QUARTERWORD) / 4)) as usize].int();
x = self.clean_box(q + 1, self.cur_style);
if (self.mem[(q + 3) as usize].rh() != EMPTY) && (self.mem[q as usize].b1() != LIMITS) {
let t3 = (x + WIDTH_OFFSET) as usize;
let t4 = self.mem[(x + WIDTH_OFFSET) as usize].int() - delta;
self.mem[t3].set_int(t4);
}
let t5 = self.half(self.mem[(x + HEIGHT_OFFSET) as usize].int() - self.mem[(x + DEPTH_OFFSET) as usize].int()) - self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
let t6 = (x + 4) as usize;
self.mem[t6].set_int(t5);
self.mem[(q + 1) as usize].set_rh(SUB_BOX);
self.mem[(q + 1) as usize].set_lh(x);
} else {
delta = 0;
}
if self.mem[q as usize].b1() == LIMITS {
x = self.clean_box(q + 2, ((2 * (self.cur_style / 4)) + SCRIPT_STYLE) + (self.cur_style % 2));
y = self.clean_box(q + 1, self.cur_style);
z = self.clean_box(q + 3, ((2 * (self.cur_style / 4)) + SCRIPT_STYLE) + CRAMPED);
v = self.new_null_box();
self.mem[v as usize].set_b0(VLIST_NODE);
let t10 = (v + WIDTH_OFFSET) as usize;
let t11 = self.mem[(y + WIDTH_OFFSET) as usize].int();
self.mem[t10].set_int(t11);
if self.mem[(x + WIDTH_OFFSET) as usize].int() > self.mem[(v + WIDTH_OFFSET) as usize].int() {
let t12 = (v + WIDTH_OFFSET) as usize;
let t13 = self.mem[(x + WIDTH_OFFSET) as usize].int();
self.mem[t12].set_int(t13);
}
if self.mem[(z + WIDTH_OFFSET) as usize].int() > self.mem[(v + WIDTH_OFFSET) as usize].int() {
let t14 = (v + WIDTH_OFFSET) as usize;
let t15 = self.mem[(z + WIDTH_OFFSET) as usize].int();
self.mem[t14].set_int(t15);
}
x = self.rebox(x, self.mem[(v + WIDTH_OFFSET) as usize].int());
y = self.rebox(y, self.mem[(v + WIDTH_OFFSET) as usize].int());
z = self.rebox(z, self.mem[(v + WIDTH_OFFSET) as usize].int());
let t16 = self.half(delta);
let t17 = (x + 4) as usize;
self.mem[t17].set_int(t16);
let t18 = (z + 4) as usize;
let t19 = -self.mem[(x + 4) as usize].int();
self.mem[t18].set_int(t19);
let t20 = (v + HEIGHT_OFFSET) as usize;
let t21 = self.mem[(y + HEIGHT_OFFSET) as usize].int();
self.mem[t20].set_int(t21);
let t22 = (v + DEPTH_OFFSET) as usize;
let t23 = self.mem[(y + DEPTH_OFFSET) as usize].int();
self.mem[t22].set_int(t23);
if self.mem[(q + 2) as usize].rh() == EMPTY {
self.free_node(x, BOX_NODE_SIZE);
self.mem[(v + LIST_OFFSET) as usize].set_rh(y);
} else {
shift_up = self.font_info[(11 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() - self.mem[(x + DEPTH_OFFSET) as usize].int();
if shift_up < self.font_info[(9 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() {
shift_up = self.font_info[(9 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
p = self.new_kern(shift_up);
self.mem[p as usize].set_rh(y);
self.mem[x as usize].set_rh(p);
p = self.new_kern(self.font_info[(13 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int());
self.mem[p as usize].set_rh(x);
self.mem[(v + LIST_OFFSET) as usize].set_rh(p);
let t29 = (v + HEIGHT_OFFSET) as usize;
let t30 = (((self.mem[(v + HEIGHT_OFFSET) as usize].int() + self.font_info[(13 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int()) + self.mem[(x + HEIGHT_OFFSET) as usize].int()) + self.mem[(x + DEPTH_OFFSET) as usize].int()) + shift_up;
self.mem[t29].set_int(t30);
}
if self.mem[(q + 3) as usize].rh() == EMPTY {
self.free_node(z, BOX_NODE_SIZE);
} else {
shift_down = self.font_info[(12 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() - self.mem[(z + HEIGHT_OFFSET) as usize].int();
if shift_down < self.font_info[(10 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() {
shift_down = self.font_info[(10 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
p = self.new_kern(shift_down);
self.mem[y as usize].set_rh(p);
self.mem[p as usize].set_rh(z);
p = self.new_kern(self.font_info[(13 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int());
self.mem[z as usize].set_rh(p);
let t34 = (v + DEPTH_OFFSET) as usize;
let t35 = (((self.mem[(v + DEPTH_OFFSET) as usize].int() + self.font_info[(13 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int()) + self.mem[(z + HEIGHT_OFFSET) as usize].int()) + self.mem[(z + DEPTH_OFFSET) as usize].int()) + shift_down;
self.mem[t34].set_int(t35);
}
self.mem[(q + 1) as usize].set_int(v);
}
result = delta;
result }

pub fn make_ord(&mut self, mut q: i32) {
let mut a: i32 = Default::default();
let mut p: i32 = Default::default();
let mut r: i32 = Default::default();
'restart_again1: loop {
'exit_on1: {
if self.mem[(q + 3) as usize].rh() == EMPTY {
if self.mem[(q + 2) as usize].rh() == EMPTY {
if self.mem[(q + 1) as usize].rh() == MATH_CHAR {
p = self.mem[q as usize].rh();
if p != 0 {
if (self.mem[p as usize].b0() >= ORD_NOAD) && (self.mem[p as usize].b0() <= PUNCT_NOAD) {
if self.mem[(p + 1) as usize].rh() == MATH_CHAR {
if self.mem[(p + 1) as usize].b0() == self.mem[(q + 1) as usize].b0() {
self.mem[(q + 1) as usize].set_rh(MATH_TEXT_CHAR);
self.fetch(q + 1);
if ((self.cur_i.b2() - MIN_QUARTERWORD) % 4) == LIG_TAG {
a = self.lig_kern_base[(self.cur_f - FONT_BASE) as usize] + self.cur_i.b3();
self.cur_c = self.mem[(p + 1) as usize].b1();
self.cur_i = self.font_info[a as usize];
if self.cur_i.b0() > (128 + MIN_QUARTERWORD) {
a = (((self.lig_kern_base[(self.cur_f - FONT_BASE) as usize] + (256 * self.cur_i.b2())) + self.cur_i.b3()) + 32768) - (256 * (128 + MIN_QUARTERWORD));
self.cur_i = self.font_info[a as usize];
}
loop {
if self.cur_i.b1() == self.cur_c {
if self.cur_i.b0() <= (128 + MIN_QUARTERWORD) {
if self.cur_i.b2() >= (128 + MIN_QUARTERWORD) {
p = self.new_kern(self.font_info[((self.kern_base[(self.cur_f - FONT_BASE) as usize] + (256 * self.cur_i.b2())) + self.cur_i.b3()) as usize].int());
let t3 = p as usize;
let t4 = self.mem[q as usize].rh();
self.mem[t3].set_rh(t4);
self.mem[q as usize].set_rh(p);
break 'exit_on1;
} else {
if self.interrupt != 0 {
self.pause_for_instructions();
}
match self.cur_i.b2() {
1 | 5 => { // 1+min_quarterword, 5+min_quarterword
let t6 = (q + 1) as usize;
let t7 = self.cur_i.b3();
self.mem[t6].set_b1(t7);
}
2 | 6 => { // 2+min_quarterword, 6+min_quarterword
let t8 = (p + 1) as usize;
let t9 = self.cur_i.b3();
self.mem[t8].set_b1(t9);
}
3 | 7 | 11 => { // 3+min_quarterword, 7+min_quarterword, 11+min_quarterword
r = self.new_noad();
let t10 = (r + 1) as usize;
let t11 = self.cur_i.b3();
self.mem[t10].set_b1(t11);
let t12 = (r + 1) as usize;
let t13 = self.mem[(q + 1) as usize].b0();
self.mem[t12].set_b0(t13);
self.mem[q as usize].set_rh(r);
self.mem[r as usize].set_rh(p);
if self.cur_i.b2() < (11 + MIN_QUARTERWORD) {
self.mem[(r + 1) as usize].set_rh(MATH_CHAR);
} else {
self.mem[(r + 1) as usize].set_rh(MATH_TEXT_CHAR);
}
}
_ => {
let t18 = q as usize;
let t19 = self.mem[p as usize].rh();
self.mem[t18].set_rh(t19);
let t20 = (q + 1) as usize;
let t21 = self.cur_i.b3();
self.mem[t20].set_b1(t21);
let t22 = (q + 3) as usize;
let t23 = self.mem[(p + 3) as usize];
self.mem[t22] = t23;
let t24 = (q + 2) as usize;
let t25 = self.mem[(p + 2) as usize];
self.mem[t24] = t25;
self.free_node(p, NOAD_SIZE);
}
}
if self.cur_i.b2() > (3 + MIN_QUARTERWORD) {
break 'exit_on1;
}
self.mem[(q + 1) as usize].set_rh(MATH_CHAR);
continue 'restart_again1;
}
}
}
if self.cur_i.b0() >= (128 + MIN_QUARTERWORD) {
break 'exit_on1;
}
a = ((a + self.cur_i.b0()) - MIN_QUARTERWORD) + 1;
self.cur_i = self.font_info[a as usize];
}
}
}
}
}
}
}
}
}
}
break; }
}

pub fn make_scripts(&mut self, mut q: i32, mut delta: i32) {
let mut p: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut z: i32 = Default::default();
let mut shift_up: i32 = Default::default();
let mut shift_down: i32 = Default::default();
let mut clr: i32 = Default::default();
let mut t: i32 = Default::default();
p = self.mem[(q + 1) as usize].int();
if p >= self.hi_mem_min {
shift_up = 0;
shift_down = 0;
} else {
z = self.hpack(p, 0, ADDITIONAL);
if self.cur_style < SCRIPT_STYLE {
t = SCRIPT_SIZE;
} else {
t = SCRIPT_SCRIPT_SIZE;
}
shift_up = self.mem[(z + HEIGHT_OFFSET) as usize].int() - self.font_info[(18 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + t - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
shift_down = self.mem[(z + DEPTH_OFFSET) as usize].int() + self.font_info[(19 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + t - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
self.free_node(z, BOX_NODE_SIZE);
}
if self.mem[(q + 2) as usize].rh() == EMPTY {
x = self.clean_box(q + 3, ((2 * (self.cur_style / 4)) + SCRIPT_STYLE) + CRAMPED);
let t1 = (x + WIDTH_OFFSET) as usize;
let t2 = self.mem[(x + WIDTH_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + SCRIPT_SPACE_CODE - ACTIVE_BASE) as usize].int();
self.mem[t1].set_int(t2);
if shift_down < self.font_info[(16 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() {
shift_down = self.font_info[(16 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
clr = self.mem[(x + HEIGHT_OFFSET) as usize].int() - ((self.font_info[(5 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() * 4).abs() / 5);
if shift_down < clr {
shift_down = clr;
}
self.mem[(x + 4) as usize].set_int(shift_down);
} else {
x = self.clean_box(q + 2, ((2 * (self.cur_style / 4)) + SCRIPT_STYLE) + (self.cur_style % 2));
let t4 = (x + WIDTH_OFFSET) as usize;
let t5 = self.mem[(x + WIDTH_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + SCRIPT_SPACE_CODE - ACTIVE_BASE) as usize].int();
self.mem[t4].set_int(t5);
if (self.cur_style & 1 != 0) {
clr = self.font_info[(15 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
if self.cur_style < TEXT_STYLE {
clr = self.font_info[(13 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
} else {
clr = self.font_info[(14 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
}
if shift_up < clr {
shift_up = clr;
}
clr = self.mem[(x + DEPTH_OFFSET) as usize].int() + (self.font_info[(5 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int().abs() / 4);
if shift_up < clr {
shift_up = clr;
}
if self.mem[(q + 3) as usize].rh() == EMPTY {
self.mem[(x + 4) as usize].set_int(-shift_up);
} else {
y = self.clean_box(q + 3, ((2 * (self.cur_style / 4)) + SCRIPT_STYLE) + CRAMPED);
let t7 = (y + WIDTH_OFFSET) as usize;
let t8 = self.mem[(y + WIDTH_OFFSET) as usize].int() + self.eqtb[(DIMEN_BASE + SCRIPT_SPACE_CODE - ACTIVE_BASE) as usize].int();
self.mem[t7].set_int(t8);
if shift_down < self.font_info[(17 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() {
shift_down = self.font_info[(17 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
clr = (4 * self.font_info[(8 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 3) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int()) - ((shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int()) - (self.mem[(y + HEIGHT_OFFSET) as usize].int() - shift_down));
if clr > 0 {
shift_down = shift_down + clr;
clr = ((self.font_info[(5 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int() * 4).abs() / 5) - (shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int());
if clr > 0 {
shift_up = shift_up + clr;
shift_down = shift_down - clr;
}
}
self.mem[(x + 4) as usize].set_int(delta);
p = self.new_kern((shift_up - self.mem[(x + DEPTH_OFFSET) as usize].int()) - (self.mem[(y + HEIGHT_OFFSET) as usize].int() - shift_down));
self.mem[x as usize].set_rh(p);
self.mem[p as usize].set_rh(y);
x = self.vpackage(x, 0, ADDITIONAL, 1073741823);
self.mem[(x + 4) as usize].set_int(shift_down);
}
}
if self.mem[(q + 1) as usize].int() == 0 {
self.mem[(q + 1) as usize].set_int(x);
} else {
p = self.mem[(q + 1) as usize].int();
while self.mem[p as usize].rh() != 0 {
p = self.mem[p as usize].rh();
}
self.mem[p as usize].set_rh(x);
}
}

pub fn make_left_right(&mut self, mut q: i32, mut style: i32, mut max_d: i32, mut max_h: i32) -> i32 {
let mut result: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut delta1: i32 = Default::default();
let mut delta2: i32 = Default::default();
self.cur_style = style;
if self.cur_style < SCRIPT_STYLE {
self.cur_size = TEXT_SIZE;
} else {
self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
}
self.cur_mu = self.x_over_n(self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int(), 18);
delta2 = max_d + self.font_info[(22 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + self.cur_size - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
delta1 = (max_h + max_d) - delta2;
if delta2 > delta1 {
delta1 = delta2;
}
delta = (delta1 / 500) * self.eqtb[(INT_BASE + DELIMITER_FACTOR_CODE - ACTIVE_BASE) as usize].int();
delta2 = (delta1 + delta1) - self.eqtb[(DIMEN_BASE + DELIMITER_SHORTFALL_CODE - ACTIVE_BASE) as usize].int();
if delta < delta2 {
delta = delta2;
}
let t1 = self.var_delimiter(q + 1, self.cur_size, delta);
let t2 = (q + 1) as usize;
self.mem[t2].set_int(t1);
result = self.mem[q as usize].b0() - (LEFT_NOAD - OPEN_NOAD);
result }

pub fn push_alignment(&mut self) {
let mut p: i32 = Default::default();
p = self.get_node(ALIGN_STACK_NODE_SIZE);
let t1 = p as usize;
let t2 = self.align_ptr;
self.mem[t1].set_rh(t2);
let t3 = p as usize;
let t4 = self.cur_align;
self.mem[t3].set_lh(t4);
let t5 = (p + 1) as usize;
let t6 = self.mem[(self.size.mem_top - 8) as usize].rh();
self.mem[t5].set_lh(t6);
let t7 = (p + 1) as usize;
let t8 = self.cur_span;
self.mem[t7].set_rh(t8);
let t9 = (p + 2) as usize;
let t10 = self.cur_loop;
self.mem[t9].set_int(t10);
let t11 = (p + 3) as usize;
let t12 = self.align_state;
self.mem[t11].set_int(t12);
let t13 = (p + 4) as usize;
let t14 = self.cur_head;
self.mem[t13].set_lh(t14);
let t15 = (p + 4) as usize;
let t16 = self.cur_tail;
self.mem[t15].set_rh(t16);
self.align_ptr = p;
self.cur_head = self.get_avail();
}

pub fn pop_alignment(&mut self) {
let mut p: i32 = Default::default();
let t1 = self.cur_head as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = self.cur_head;
self.dyn_used = self.dyn_used - 1;
p = self.align_ptr;
self.cur_tail = self.mem[(p + 4) as usize].rh();
self.cur_head = self.mem[(p + 4) as usize].lh();
self.align_state = self.mem[(p + 3) as usize].int();
self.cur_loop = self.mem[(p + 2) as usize].int();
self.cur_span = self.mem[(p + 1) as usize].rh();
let t3 = (self.size.mem_top - 8) as usize;
let t4 = self.mem[(p + 1) as usize].lh();
self.mem[t3].set_rh(t4);
self.cur_align = self.mem[p as usize].lh();
self.align_ptr = self.mem[p as usize].rh();
self.free_node(p, ALIGN_STACK_NODE_SIZE);
}

pub fn get_preamble_token(&mut self) {
'restart_again1: loop {
self.get_token();
while (self.cur_chr == SPAN_CODE) && (self.cur_cmd == TAB_MARK) {
self.get_token();
if self.cur_cmd > MAX_COMMAND {
self.expand();
self.get_token();
}
}
if self.cur_cmd == ENDV {
self.fatal_error(604);
}
if (self.cur_cmd == ASSIGN_GLUE) && (self.cur_chr == (GLUE_BASE + TAB_SKIP_CODE)) {
self.scan_optional_equals();
self.scan_glue(GLUE_VAL);
if self.eqtb[(INT_BASE + GLOBAL_DEFS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.geq_define(GLUE_BASE + TAB_SKIP_CODE, GLUE_REF, self.cur_val);
} else {
self.eq_define(GLUE_BASE + TAB_SKIP_CODE, GLUE_REF, self.cur_val);
}
continue 'restart_again1;
}
break; }
}

pub fn align_peek(&mut self) {
'restart_again1: loop {
self.align_state = 1000000;
loop {
self.get_x_or_protected();
if self.cur_cmd != SPACER { break; } }
if self.cur_cmd == NO_ALIGN {
self.scan_left_brace();
self.new_save_level(NO_ALIGN_GROUP);
if self.cur_list.mode_field == (-VMODE) {
self.normal_paragraph();
}
} else {
if self.cur_cmd == RIGHT_BRACE {
self.fin_align();
} else {
if (self.cur_cmd == CAR_RET) && (self.cur_chr == CR_CR_CODE) {
continue 'restart_again1;
} else {
self.init_row();
self.init_col();
}
}
}
break; }
}

pub fn normal_paragraph(&mut self) {
if self.eqtb[(INT_BASE + LOOSENESS_CODE - ACTIVE_BASE) as usize].int() != 0 {
self.eq_word_define(INT_BASE + LOOSENESS_CODE, 0);
}
if self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int() != 0 {
self.eq_word_define(DIMEN_BASE + HANG_INDENT_CODE, 0);
}
if self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].int() != 1 {
self.eq_word_define(INT_BASE + HANG_AFTER_CODE, 1);
}
if self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.eq_define(PAR_SHAPE_LOC, SHAPE_REF, 0);
}
if self.eqtb[(INTER_LINE_PENALTIES_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.eq_define(INTER_LINE_PENALTIES_LOC, SHAPE_REF, 0);
}
}

pub fn init_align(&mut self) {
let mut save_cs_ptr: i32 = Default::default();
let mut p: i32 = Default::default();
save_cs_ptr = self.cur_cs;
self.push_alignment();
self.align_state = -1000000;
if (self.cur_list.mode_field == MMODE) && ((self.cur_list.tail_field != self.cur_list.head_field) || (self.cur_list.aux_field.int() != 0)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(689);
self.print_esc(523);
self.print(906);
self.help_ptr = 3;
self.help_line[2] = 907;
self.help_line[1] = 908;
self.help_line[0] = 909;
self.error();
self.flush_math();
}
self.push_nest();
if self.cur_list.mode_field == MMODE {
self.cur_list.mode_field = -VMODE;
self.cur_list.aux_field.set_int(self.nest[(self.nest_ptr - 2) as usize].aux_field.int());
} else {
if self.cur_list.mode_field > 0 {
self.cur_list.mode_field = -self.cur_list.mode_field;
}
}
self.scan_spec(ALIGN_GROUP, false);
self.mem[(self.size.mem_top - 8) as usize].set_rh(0);
self.cur_align = self.size.mem_top - 8;
self.cur_loop = 0;
self.scanner_status = ALIGNING;
self.warning_index = save_cs_ptr;
self.align_state = -1000000;
'done_on1: {
loop {
let t7 = self.new_param_glue(TAB_SKIP_CODE);
let t8 = self.cur_align as usize;
self.mem[t8].set_rh(t7);
self.cur_align = self.mem[self.cur_align as usize].rh();
if self.cur_cmd == CAR_RET {
break 'done_on1;
}
p = self.size.mem_top - 4;
self.mem[p as usize].set_rh(0);
'done1_on6: {
loop {
self.get_preamble_token();
if self.cur_cmd == MAC_PARAM {
break 'done1_on6;
}
if ((self.cur_cmd <= CAR_RET) && (self.cur_cmd >= TAB_MARK)) && (self.align_state == (-1000000)) {
if ((p == (self.size.mem_top - 4)) && (self.cur_loop == 0)) && (self.cur_cmd == TAB_MARK) {
self.cur_loop = self.cur_align;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(915);
self.help_ptr = 3;
self.help_line[2] = 916;
self.help_line[1] = 917;
self.help_line[0] = 918;
self.back_error();
break 'done1_on6;
}
} else {
if (self.cur_cmd != SPACER) || (p != (self.size.mem_top - 4)) {
let t13 = self.get_avail();
let t14 = p as usize;
self.mem[t14].set_rh(t13);
p = self.mem[p as usize].rh();
let t15 = p as usize;
let t16 = self.cur_tok;
self.mem[t15].set_lh(t16);
}
}
}
}
let t17 = self.new_null_box();
let t18 = self.cur_align as usize;
self.mem[t18].set_rh(t17);
self.cur_align = self.mem[self.cur_align as usize].rh();
let t19 = self.cur_align as usize;
let t20 = self.size.mem_top - 9;
self.mem[t19].set_lh(t20);
let t21 = (self.cur_align + WIDTH_OFFSET) as usize;
self.mem[t21].set_int(-1073741824);
let t22 = (self.cur_align + HEIGHT_OFFSET) as usize;
let t23 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t22].set_int(t23);
p = self.size.mem_top - 4;
self.mem[p as usize].set_rh(0);
'done2_on6: {
loop {
'continue_again25: loop {
self.get_preamble_token();
if ((self.cur_cmd <= CAR_RET) && (self.cur_cmd >= TAB_MARK)) && (self.align_state == (-1000000)) {
break 'done2_on6;
}
if self.cur_cmd == MAC_PARAM {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(919);
self.help_ptr = 3;
self.help_line[2] = 916;
self.help_line[1] = 917;
self.help_line[0] = 920;
self.error();
continue 'continue_again25;
}
break; }
let t29 = self.get_avail();
let t30 = p as usize;
self.mem[t30].set_rh(t29);
p = self.mem[p as usize].rh();
let t31 = p as usize;
let t32 = self.cur_tok;
self.mem[t31].set_lh(t32);
}
}
let t33 = self.get_avail();
let t34 = p as usize;
self.mem[t34].set_rh(t33);
p = self.mem[p as usize].rh();
self.mem[p as usize].set_lh(4095 + FROZEN_END_TEMPLATE);
let t36 = (self.cur_align + DEPTH_OFFSET) as usize;
let t37 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t36].set_int(t37);
}
}
self.scanner_status = NORMAL;
self.new_save_level(ALIGN_GROUP);
if self.eqtb[(EVERY_CR_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_CR_LOC - ACTIVE_BASE) as usize].rh(), EVERY_CR_TEXT);
}
self.align_peek();
}

pub fn init_span(&mut self, mut p: i32) {
self.push_nest();
if self.cur_list.mode_field == (-HMODE) {
self.cur_list.aux_field.set_lh(1000);
} else {
self.cur_list.aux_field.set_int(-65536000);
self.normal_paragraph();
}
self.cur_span = p;
}

pub fn init_row(&mut self) {
self.push_nest();
self.cur_list.mode_field = ((-HMODE) - VMODE) - self.cur_list.mode_field;
if self.cur_list.mode_field == (-HMODE) {
self.cur_list.aux_field.set_lh(0);
} else {
self.cur_list.aux_field.set_int(0);
}
let t1 = self.new_glue(self.mem[(self.mem[(self.size.mem_top - 8) as usize].rh() + 1) as usize].lh());
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t3 = self.cur_list.tail_field as usize;
let t4 = TAB_SKIP_CODE + 1;
self.mem[t3].set_b1(t4);
self.cur_align = self.mem[self.mem[(self.size.mem_top - 8) as usize].rh() as usize].rh();
self.cur_tail = self.cur_head;
self.init_span(self.cur_align);
}

pub fn init_col(&mut self) {
let t1 = (self.cur_align + LIST_OFFSET) as usize;
let t2 = self.cur_cmd;
self.mem[t1].set_lh(t2);
if self.cur_cmd == OMIT {
self.align_state = 0;
} else {
self.back_input();
self.begin_token_list(self.mem[(self.cur_align + HEIGHT_OFFSET) as usize].int(), U_TEMPLATE);
}
}

pub fn fin_col(&mut self) -> bool {
let mut result: bool = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut u: i32 = Default::default();
let mut w: i32 = Default::default();
let mut o: i32 = Default::default();
let mut n: i32 = Default::default();
if self.cur_align == 0 {
self.confusion(921);
}
q = self.mem[self.cur_align as usize].rh();
if q == 0 {
self.confusion(921);
}
if self.align_state < 500000 {
self.fatal_error(604);
}
p = self.mem[q as usize].rh();
if (p == 0) && (self.mem[(self.cur_align + LIST_OFFSET) as usize].lh() < CR_CODE) {
if self.cur_loop != 0 {
let t2 = self.new_null_box();
let t3 = q as usize;
self.mem[t3].set_rh(t2);
p = self.mem[q as usize].rh();
self.mem[p as usize].set_lh(self.size.mem_top - 9);
self.mem[(p + WIDTH_OFFSET) as usize].set_int(-1073741824);
self.cur_loop = self.mem[self.cur_loop as usize].rh();
q = self.size.mem_top - 4;
r = self.mem[(self.cur_loop + HEIGHT_OFFSET) as usize].int();
while r != 0 {
let t6 = self.get_avail();
let t7 = q as usize;
self.mem[t7].set_rh(t6);
q = self.mem[q as usize].rh();
let t8 = q as usize;
let t9 = self.mem[r as usize].lh();
self.mem[t8].set_lh(t9);
r = self.mem[r as usize].rh();
}
self.mem[q as usize].set_rh(0);
let t11 = (p + HEIGHT_OFFSET) as usize;
let t12 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t11].set_int(t12);
q = self.size.mem_top - 4;
r = self.mem[(self.cur_loop + DEPTH_OFFSET) as usize].int();
while r != 0 {
let t13 = self.get_avail();
let t14 = q as usize;
self.mem[t14].set_rh(t13);
q = self.mem[q as usize].rh();
let t15 = q as usize;
let t16 = self.mem[r as usize].lh();
self.mem[t15].set_lh(t16);
r = self.mem[r as usize].rh();
}
self.mem[q as usize].set_rh(0);
let t18 = (p + DEPTH_OFFSET) as usize;
let t19 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t18].set_int(t19);
self.cur_loop = self.mem[self.cur_loop as usize].rh();
let t20 = self.new_glue(self.mem[(self.cur_loop + 1) as usize].lh());
let t21 = p as usize;
self.mem[t21].set_rh(t20);
let t22 = self.mem[p as usize].rh() as usize;
let t23 = TAB_SKIP_CODE + 1;
self.mem[t22].set_b1(t23);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(922);
self.print_esc(911);
self.help_ptr = 3;
self.help_line[2] = 923;
self.help_line[1] = 924;
self.help_line[0] = 925;
let t27 = (self.cur_align + LIST_OFFSET) as usize;
self.mem[t27].set_lh(CR_CODE);
self.error();
}
}
'exit_on1: {
if self.mem[(self.cur_align + LIST_OFFSET) as usize].lh() != SPAN_CODE {
self.unsave();
self.new_save_level(ALIGN_GROUP);
if self.cur_list.mode_field == (-HMODE) {
self.adjust_tail = self.cur_tail;
u = self.hpack(self.mem[self.cur_list.head_field as usize].rh(), 0, ADDITIONAL);
w = self.mem[(u + WIDTH_OFFSET) as usize].int();
self.cur_tail = self.adjust_tail;
self.adjust_tail = 0;
} else {
u = self.vpackage(self.mem[self.cur_list.head_field as usize].rh(), 0, ADDITIONAL, 0);
w = self.mem[(u + HEIGHT_OFFSET) as usize].int();
}
n = MIN_QUARTERWORD;
if self.cur_span != self.cur_align {
q = self.cur_span;
loop {
n = n + 1;
q = self.mem[self.mem[q as usize].rh() as usize].rh();
if q == self.cur_align { break; } }
if n > MAX_QUARTERWORD {
self.confusion(926);
}
q = self.cur_span;
while self.mem[self.mem[q as usize].lh() as usize].rh() < n {
q = self.mem[q as usize].lh();
}
if self.mem[self.mem[q as usize].lh() as usize].rh() > n {
s = self.get_node(SPAN_NODE_SIZE);
let t28 = s as usize;
let t29 = self.mem[q as usize].lh();
self.mem[t28].set_lh(t29);
self.mem[s as usize].set_rh(n);
self.mem[q as usize].set_lh(s);
self.mem[(s + WIDTH_OFFSET) as usize].set_int(w);
} else {
if self.mem[(self.mem[q as usize].lh() + WIDTH_OFFSET) as usize].int() < w {
let t33 = (self.mem[q as usize].lh() + WIDTH_OFFSET) as usize;
self.mem[t33].set_int(w);
}
}
} else {
if w > self.mem[(self.cur_align + WIDTH_OFFSET) as usize].int() {
let t34 = (self.cur_align + WIDTH_OFFSET) as usize;
self.mem[t34].set_int(w);
}
}
self.mem[u as usize].set_b0(UNSET_NODE);
self.mem[u as usize].set_b1(n);
if self.total_stretch[(FILLL - NORMAL) as usize] != 0 {
o = FILLL;
} else {
if self.total_stretch[(FILL - NORMAL) as usize] != 0 {
o = FILL;
} else {
if self.total_stretch[(FIL - NORMAL) as usize] != 0 {
o = FIL;
} else {
o = NORMAL;
}
}
}
self.mem[(u + LIST_OFFSET) as usize].set_b1(o);
let t38 = (u + GLUE_OFFSET) as usize;
let t39 = self.total_stretch[(o - NORMAL) as usize];
self.mem[t38].set_int(t39);
if self.total_shrink[(FILLL - NORMAL) as usize] != 0 {
o = FILLL;
} else {
if self.total_shrink[(FILL - NORMAL) as usize] != 0 {
o = FILL;
} else {
if self.total_shrink[(FIL - NORMAL) as usize] != 0 {
o = FIL;
} else {
o = NORMAL;
}
}
}
self.mem[(u + LIST_OFFSET) as usize].set_b0(o);
let t41 = (u + 4) as usize;
let t42 = self.total_shrink[(o - NORMAL) as usize];
self.mem[t41].set_int(t42);
self.pop_nest();
let t43 = self.cur_list.tail_field as usize;
self.mem[t43].set_rh(u);
self.cur_list.tail_field = u;
let t44 = self.new_glue(self.mem[(self.mem[self.cur_align as usize].rh() + 1) as usize].lh());
let t45 = self.cur_list.tail_field as usize;
self.mem[t45].set_rh(t44);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t46 = self.cur_list.tail_field as usize;
let t47 = TAB_SKIP_CODE + 1;
self.mem[t46].set_b1(t47);
if self.mem[(self.cur_align + LIST_OFFSET) as usize].lh() >= CR_CODE {
result = true;
break 'exit_on1;
}
self.init_span(p);
}
self.align_state = 1000000;
loop {
self.get_x_or_protected();
if self.cur_cmd != SPACER { break; } }
self.cur_align = p;
self.init_col();
result = false;
}
result }

pub fn fin_row(&mut self) {
let mut p: i32 = Default::default();
if self.cur_list.mode_field == (-HMODE) {
p = self.hpack(self.mem[self.cur_list.head_field as usize].rh(), 0, ADDITIONAL);
self.pop_nest();
self.append_to_vlist(p);
if self.cur_head != self.cur_tail {
let t1 = self.cur_list.tail_field as usize;
let t2 = self.mem[self.cur_head as usize].rh();
self.mem[t1].set_rh(t2);
self.cur_list.tail_field = self.cur_tail;
}
} else {
p = self.vpackage(self.mem[self.cur_list.head_field as usize].rh(), 0, ADDITIONAL, 1073741823);
self.pop_nest();
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(p);
self.cur_list.tail_field = p;
self.cur_list.aux_field.set_lh(1000);
}
self.mem[p as usize].set_b0(UNSET_NODE);
self.mem[(p + GLUE_OFFSET) as usize].set_int(0);
if self.eqtb[(EVERY_CR_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_CR_LOC - ACTIVE_BASE) as usize].rh(), EVERY_CR_TEXT);
}
self.align_peek();
}

pub fn do_assignments(&mut self) {
'exit_on1: {
loop {
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
if self.cur_cmd <= MAX_NON_PREFIXED_COMMAND {
break 'exit_on1;
}
self.set_box_allowed = false;
self.prefixed_command();
self.set_box_allowed = true;
}
}
}

pub fn resume_after_display(&mut self) {
if self.cur_group != MATH_SHIFT_GROUP {
self.confusion(1182);
}
self.unsave();
self.cur_list.pg_field = self.cur_list.pg_field + 3;
self.push_nest();
self.cur_list.mode_field = HMODE;
self.cur_list.aux_field.set_lh(1000);
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.cur_lang = 0;
} else {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() > 255 {
self.cur_lang = 0;
} else {
self.cur_lang = self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int();
}
}
self.cur_list.aux_field.set_rh(self.cur_lang);
let t1 = (((self.norm_min(self.eqtb[(INT_BASE + LEFT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int()) * 64) + self.norm_min(self.eqtb[(INT_BASE + RIGHT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int())) * 65536) + self.cur_lang;
self.cur_list.pg_field = t1;
self.get_x_token();
if self.cur_cmd != SPACER {
self.back_input();
}
if self.nest_ptr == 1 {
self.build_page();
}
}

pub fn build_page(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut b: i32 = Default::default();
let mut c: i32 = Default::default();
let mut pi: i32 = Default::default();
let mut n: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut h: i32 = Default::default();
let mut w: i32 = Default::default();
'exit_on1: {
if (self.mem[(self.size.mem_top - 1) as usize].rh() == 0) || self.output_active {
break 'exit_on1;
}
loop {
'done_on2: {
'done1_on2: {
'contribute_on2: {
'update_heights_on2: {
'continue_again2: loop {
p = self.mem[(self.size.mem_top - 1) as usize].rh();
if self.last_glue != 268435455 {
self.delete_glue_ref(self.last_glue);
}
self.last_penalty = 0;
self.last_kern = 0;
self.last_node_type = self.mem[p as usize].b0() + 1;
if self.mem[p as usize].b0() == GLUE_NODE {
self.last_glue = self.mem[(p + 1) as usize].lh();
let t3 = self.last_glue as usize;
let t4 = self.mem[self.last_glue as usize].rh() + 1;
self.mem[t3].set_rh(t4);
} else {
self.last_glue = 268435455;
if self.mem[p as usize].b0() == PENALTY_NODE {
self.last_penalty = self.mem[(p + 1) as usize].int();
} else {
if self.mem[p as usize].b0() == KERN_NODE {
self.last_kern = self.mem[(p + WIDTH_OFFSET) as usize].int();
}
}
}
match self.mem[p as usize].b0() {
0 | 1 | 2 => { // hlist_node, vlist_node, rule_node
if self.page_contents < BOX_THERE {
if self.page_contents == EMPTY {
self.freeze_page_specs(BOX_THERE);
} else {
self.page_contents = BOX_THERE;
}
q = self.new_skip_param(TOP_SKIP_CODE);
if self.mem[(self.temp_ptr + WIDTH_OFFSET) as usize].int() > self.mem[(p + HEIGHT_OFFSET) as usize].int() {
let t5 = (self.temp_ptr + WIDTH_OFFSET) as usize;
let t6 = self.mem[(self.temp_ptr + WIDTH_OFFSET) as usize].int() - self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t5].set_int(t6);
} else {
let t7 = (self.temp_ptr + WIDTH_OFFSET) as usize;
self.mem[t7].set_int(0);
}
self.mem[q as usize].set_rh(p);
self.mem[(self.size.mem_top - 1) as usize].set_rh(q);
continue 'continue_again2;
} else {
let t10 = 1;
let t11 = (self.page_so_far[1] + self.page_so_far[7]) + self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.page_so_far[t10] = t11;
let t12 = 7;
let t13 = self.mem[(p + DEPTH_OFFSET) as usize].int();
self.page_so_far[t12] = t13;
break 'contribute_on2;
}
}
8 => { // whatsit_node
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
let t14 = 1;
let t15 = (self.page_so_far[1] + self.page_so_far[7]) + self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.page_so_far[t14] = t15;
let t16 = 7;
let t17 = self.mem[(p + DEPTH_OFFSET) as usize].int();
self.page_so_far[t16] = t17;
}
break 'contribute_on2;
}
10 => { // glue_node
if self.page_contents < BOX_THERE {
break 'done1_on2;
} else {
if self.mem[self.page_tail as usize].b0() < MATH_NODE {
pi = 0;
} else {
break 'update_heights_on2;
}
}
}
11 => { // kern_node
if self.page_contents < BOX_THERE {
break 'done1_on2;
} else {
if self.mem[p as usize].rh() == 0 {
break 'exit_on1;
} else {
if self.mem[self.mem[p as usize].rh() as usize].b0() == GLUE_NODE {
pi = 0;
} else {
break 'update_heights_on2;
}
}
}
}
12 => { // penalty_node
if self.page_contents < BOX_THERE {
break 'done1_on2;
} else {
pi = self.mem[(p + 1) as usize].int();
}
}
4 => { // mark_node
break 'contribute_on2;
}
3 => { // ins_node
if self.page_contents == EMPTY {
self.freeze_page_specs(INSERTS_ONLY);
}
n = self.mem[p as usize].b1();
r = self.size.mem_top;
while n >= self.mem[self.mem[r as usize].rh() as usize].b1() {
r = self.mem[r as usize].rh();
}
n = n - MIN_QUARTERWORD;
if self.mem[r as usize].b1() != (n + MIN_QUARTERWORD) {
q = self.get_node(PAGE_INS_NODE_SIZE);
let t18 = q as usize;
let t19 = self.mem[r as usize].rh();
self.mem[t18].set_rh(t19);
self.mem[r as usize].set_rh(q);
r = q;
self.mem[r as usize].set_b1(n + MIN_QUARTERWORD);
self.mem[r as usize].set_b0(INSERTING);
self.ensure_vbox(n);
if self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() == 0 {
self.mem[(r + HEIGHT_OFFSET) as usize].set_int(0);
} else {
let t24 = (r + HEIGHT_OFFSET) as usize;
let t25 = self.mem[(self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() + HEIGHT_OFFSET) as usize].int() + self.mem[(self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() + DEPTH_OFFSET) as usize].int();
self.mem[t24].set_int(t25);
}
self.mem[(r + 2) as usize].set_lh(0);
q = self.eqtb[(SKIP_BASE + n - ACTIVE_BASE) as usize].rh();
if self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int() == 1000 {
h = self.mem[(r + HEIGHT_OFFSET) as usize].int();
} else {
h = self.x_over_n(self.mem[(r + HEIGHT_OFFSET) as usize].int(), 1000) * self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int();
}
let t27 = 0;
let t28 = (self.page_so_far[0] - h) - self.mem[(q + WIDTH_OFFSET) as usize].int();
self.page_so_far[t27] = t28;
let t29 = (2 + self.mem[q as usize].b0()) as usize;
let t30 = self.page_so_far[(2 + self.mem[q as usize].b0()) as usize] + self.mem[(q + 2) as usize].int();
self.page_so_far[t29] = t30;
let t31 = 6;
let t32 = self.page_so_far[6] + self.mem[(q + 3) as usize].int();
self.page_so_far[t31] = t32;
if (self.mem[q as usize].b1() != NORMAL) && (self.mem[(q + 3) as usize].int() != 0) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1010);
self.print_esc(400);
self.print_int(n);
self.help_ptr = 3;
self.help_line[2] = 1011;
self.help_line[1] = 1012;
self.help_line[0] = 934;
self.error();
}
}
if self.mem[r as usize].b0() == SPLIT_UP {
self.insert_penalties = self.insert_penalties + self.mem[(p + 1) as usize].int();
} else {
self.mem[(r + 2) as usize].set_rh(p);
delta = ((self.page_so_far[0] - self.page_so_far[1]) - self.page_so_far[7]) + self.page_so_far[6];
if self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int() == 1000 {
h = self.mem[(p + HEIGHT_OFFSET) as usize].int();
} else {
h = self.x_over_n(self.mem[(p + HEIGHT_OFFSET) as usize].int(), 1000) * self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int();
}
if ((h <= 0) || (h <= delta)) && ((self.mem[(p + HEIGHT_OFFSET) as usize].int() + self.mem[(r + HEIGHT_OFFSET) as usize].int()) <= self.eqtb[(SCALED_BASE + n - ACTIVE_BASE) as usize].int()) {
let t37 = 0;
let t38 = self.page_so_far[0] - h;
self.page_so_far[t37] = t38;
let t39 = (r + HEIGHT_OFFSET) as usize;
let t40 = self.mem[(r + HEIGHT_OFFSET) as usize].int() + self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t39].set_int(t40);
} else {
if self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int() <= 0 {
w = 1073741823;
} else {
w = (self.page_so_far[0] - self.page_so_far[1]) - self.page_so_far[7];
if self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int() != 1000 {
w = self.x_over_n(w, self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int()) * 1000;
}
}
if w > (self.eqtb[(SCALED_BASE + n - ACTIVE_BASE) as usize].int() - self.mem[(r + HEIGHT_OFFSET) as usize].int()) {
w = self.eqtb[(SCALED_BASE + n - ACTIVE_BASE) as usize].int() - self.mem[(r + HEIGHT_OFFSET) as usize].int();
}
q = self.vert_break(self.mem[(p + 4) as usize].lh(), w, self.mem[(p + DEPTH_OFFSET) as usize].int());
let t41 = (r + HEIGHT_OFFSET) as usize;
let t42 = self.mem[(r + HEIGHT_OFFSET) as usize].int() + self.best_height_plus_depth;
self.mem[t41].set_int(t42);
if self.eqtb[(INT_BASE + TRACING_PAGES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
self.print_nl(1013);
self.print_int(n);
self.print(1014);
self.print_scaled(w);
self.print_char(44);
self.print_scaled(self.best_height_plus_depth);
self.print(943);
if q == 0 {
self.print_int(EJECT_PENALTY);
} else {
if self.mem[q as usize].b0() == PENALTY_NODE {
self.print_int(self.mem[(q + 1) as usize].int());
} else {
self.print_char(48);
}
}
self.end_diagnostic(false);
}
if self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int() != 1000 {
self.best_height_plus_depth = self.x_over_n(self.best_height_plus_depth, 1000) * self.eqtb[(COUNT_BASE + n - ACTIVE_BASE) as usize].int();
}
let t43 = 0;
let t44 = self.page_so_far[0] - self.best_height_plus_depth;
self.page_so_far[t43] = t44;
self.mem[r as usize].set_b0(SPLIT_UP);
self.mem[(r + 1) as usize].set_rh(q);
self.mem[(r + 1) as usize].set_lh(p);
if q == 0 {
self.insert_penalties = self.insert_penalties + EJECT_PENALTY;
} else {
if self.mem[q as usize].b0() == PENALTY_NODE {
self.insert_penalties = self.insert_penalties + self.mem[(q + 1) as usize].int();
}
}
}
}
break 'contribute_on2;
}
_ => {
self.confusion(1005);
}
}
break; }
if pi < INF_PENALTY {
if self.page_so_far[1] < self.page_so_far[0] {
if ((self.page_so_far[3] != 0) || (self.page_so_far[4] != 0)) || (self.page_so_far[5] != 0) {
b = 0;
} else {
b = self.badness(self.page_so_far[0] - self.page_so_far[1], self.page_so_far[2]);
}
} else {
if (self.page_so_far[1] - self.page_so_far[0]) > self.page_so_far[6] {
b = 1073741823;
} else {
b = self.badness(self.page_so_far[1] - self.page_so_far[0], self.page_so_far[6]);
}
}
if b < 1073741823 {
if pi <= EJECT_PENALTY {
c = pi;
} else {
if b < INF_BAD {
c = (b + pi) + self.insert_penalties;
} else {
c = 100000;
}
}
} else {
c = b;
}
if self.insert_penalties >= 10000 {
c = 1073741823;
}
if self.eqtb[(INT_BASE + TRACING_PAGES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
self.print_nl(37);
self.print(939);
self.print_totals();
self.print(1008);
self.print_scaled(self.page_so_far[0]);
self.print(942);
if b == 1073741823 {
self.print_char(42);
} else {
self.print_int(b);
}
self.print(943);
self.print_int(pi);
self.print(1009);
if c == 1073741823 {
self.print_char(42);
} else {
self.print_int(c);
}
if c <= self.least_page_cost {
self.print_char(35);
}
self.end_diagnostic(false);
}
if c <= self.least_page_cost {
self.best_page_break = p;
self.best_size = self.page_so_far[0];
self.least_page_cost = c;
r = self.mem[self.size.mem_top as usize].rh();
while r != self.size.mem_top {
let t48 = (r + 2) as usize;
let t49 = self.mem[(r + 2) as usize].rh();
self.mem[t48].set_lh(t49);
r = self.mem[r as usize].rh();
}
}
if (c == 1073741823) || (pi <= EJECT_PENALTY) {
self.fire_up(p);
if self.output_active {
break 'exit_on1;
}
break 'done_on2;
}
}
if (self.mem[p as usize].b0() < GLUE_NODE) || (self.mem[p as usize].b0() > KERN_NODE) {
break 'contribute_on2;
}
}
if self.mem[p as usize].b0() == KERN_NODE {
q = p;
} else {
q = self.mem[(p + 1) as usize].lh();
let t50 = (2 + self.mem[q as usize].b0()) as usize;
let t51 = self.page_so_far[(2 + self.mem[q as usize].b0()) as usize] + self.mem[(q + 2) as usize].int();
self.page_so_far[t50] = t51;
let t52 = 6;
let t53 = self.page_so_far[6] + self.mem[(q + 3) as usize].int();
self.page_so_far[t52] = t53;
if (self.mem[q as usize].b1() != NORMAL) && (self.mem[(q + 3) as usize].int() != 0) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1006);
self.help_ptr = 4;
self.help_line[3] = 1007;
self.help_line[2] = 975;
self.help_line[1] = 976;
self.help_line[0] = 934;
self.error();
r = self.new_spec(q);
self.mem[r as usize].set_b1(NORMAL);
self.delete_glue_ref(q);
self.mem[(p + 1) as usize].set_lh(r);
q = r;
}
}
let t60 = 1;
let t61 = (self.page_so_far[1] + self.page_so_far[7]) + self.mem[(q + WIDTH_OFFSET) as usize].int();
self.page_so_far[t60] = t61;
self.page_so_far[7] = 0;
}
if self.page_so_far[7] > self.page_max_depth {
let t63 = 1;
let t64 = (self.page_so_far[1] + self.page_so_far[7]) - self.page_max_depth;
self.page_so_far[t63] = t64;
let t65 = 7;
let t66 = self.page_max_depth;
self.page_so_far[t65] = t66;
}
let t67 = self.page_tail as usize;
self.mem[t67].set_rh(p);
self.page_tail = p;
let t68 = (self.size.mem_top - 1) as usize;
let t69 = self.mem[p as usize].rh();
self.mem[t68].set_rh(t69);
self.mem[p as usize].set_rh(0);
break 'done_on2;
}
let t71 = (self.size.mem_top - 1) as usize;
let t72 = self.mem[p as usize].rh();
self.mem[t71].set_rh(t72);
self.mem[p as usize].set_rh(0);
if self.eqtb[(INT_BASE + SAVING_VDISCARDS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize] == 0 {
self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize] = p;
} else {
let t75 = self.disc_ptr[(COPY_CODE - COPY_CODE) as usize] as usize;
self.mem[t75].set_rh(p);
}
self.disc_ptr[(COPY_CODE - COPY_CODE) as usize] = p;
} else {
self.flush_node_list(p);
}
}
if self.mem[(self.size.mem_top - 1) as usize].rh() == 0 { break; } }
if self.nest_ptr == 0 {
self.cur_list.tail_field = self.size.mem_top - 1;
} else {
self.nest[0].tail_field = self.size.mem_top - 1;
}
}
}

pub fn fin_align(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
let mut t: i32 = Default::default();
let mut w: i32 = Default::default();
let mut o: i32 = Default::default();
let mut n: i32 = Default::default();
let mut rule_save: i32 = Default::default();
let mut aux_save: Word = Default::default();
if self.cur_group != ALIGN_GROUP {
self.confusion(927);
}
self.unsave();
if self.cur_group != ALIGN_GROUP {
self.confusion(928);
}
self.unsave();
if self.nest[(self.nest_ptr - 1) as usize].mode_field == MMODE {
o = self.eqtb[(DIMEN_BASE + DISPLAY_INDENT_CODE - ACTIVE_BASE) as usize].int();
} else {
o = 0;
}
q = self.mem[self.mem[(self.size.mem_top - 8) as usize].rh() as usize].rh();
loop {
self.flush_list(self.mem[(q + HEIGHT_OFFSET) as usize].int());
self.flush_list(self.mem[(q + DEPTH_OFFSET) as usize].int());
p = self.mem[self.mem[q as usize].rh() as usize].rh();
if self.mem[(q + WIDTH_OFFSET) as usize].int() == (-1073741824) {
self.mem[(q + WIDTH_OFFSET) as usize].set_int(0);
r = self.mem[q as usize].rh();
s = self.mem[(r + 1) as usize].lh();
if s != self.size.mem_bot {
let t2 = self.size.mem_bot as usize;
let t3 = self.mem[self.size.mem_bot as usize].rh() + 1;
self.mem[t2].set_rh(t3);
self.delete_glue_ref(s);
self.mem[(r + 1) as usize].set_lh(self.size.mem_bot);
}
}
if self.mem[q as usize].lh() != (self.size.mem_top - 9) {
t = self.mem[(q + WIDTH_OFFSET) as usize].int() + self.mem[(self.mem[(self.mem[q as usize].rh() + 1) as usize].lh() + WIDTH_OFFSET) as usize].int();
r = self.mem[q as usize].lh();
s = self.size.mem_top - 9;
self.mem[s as usize].set_lh(p);
n = MIN_QUARTERWORD + 1;
loop {
let t6 = (r + WIDTH_OFFSET) as usize;
let t7 = self.mem[(r + WIDTH_OFFSET) as usize].int() - t;
self.mem[t6].set_int(t7);
u = self.mem[r as usize].lh();
while self.mem[r as usize].rh() > n {
s = self.mem[s as usize].lh();
n = self.mem[self.mem[s as usize].lh() as usize].rh() + 1;
}
if self.mem[r as usize].rh() < n {
let t8 = r as usize;
let t9 = self.mem[s as usize].lh();
self.mem[t8].set_lh(t9);
self.mem[s as usize].set_lh(r);
let t11 = r as usize;
let t12 = self.mem[r as usize].rh() - 1;
self.mem[t11].set_rh(t12);
s = r;
} else {
if self.mem[(r + WIDTH_OFFSET) as usize].int() > self.mem[(self.mem[s as usize].lh() + WIDTH_OFFSET) as usize].int() {
let t13 = (self.mem[s as usize].lh() + WIDTH_OFFSET) as usize;
let t14 = self.mem[(r + WIDTH_OFFSET) as usize].int();
self.mem[t13].set_int(t14);
}
self.free_node(r, SPAN_NODE_SIZE);
}
r = u;
if r == (self.size.mem_top - 9) { break; } }
}
self.mem[q as usize].set_b0(UNSET_NODE);
self.mem[q as usize].set_b1(MIN_QUARTERWORD);
self.mem[(q + HEIGHT_OFFSET) as usize].set_int(0);
self.mem[(q + DEPTH_OFFSET) as usize].set_int(0);
self.mem[(q + LIST_OFFSET) as usize].set_b1(NORMAL);
self.mem[(q + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(q + GLUE_OFFSET) as usize].set_int(0);
self.mem[(q + 4) as usize].set_int(0);
q = p;
if q == 0 { break; } }
self.save_ptr = self.save_ptr - 2;
self.pack_begin_line = -self.cur_list.ml_field;
if self.cur_list.mode_field == (-VMODE) {
rule_save = self.eqtb[(DIMEN_BASE + OVERFULL_RULE_CODE - ACTIVE_BASE) as usize].int();
self.eqtb[(DIMEN_BASE + OVERFULL_RULE_CODE - ACTIVE_BASE) as usize].set_int(0);
p = self.hpack(self.mem[(self.size.mem_top - 8) as usize].rh(), self.save_stack[(self.save_ptr + 1) as usize].int(), self.save_stack[(self.save_ptr + 0) as usize].int());
self.eqtb[(DIMEN_BASE + OVERFULL_RULE_CODE - ACTIVE_BASE) as usize].set_int(rule_save);
} else {
q = self.mem[self.mem[(self.size.mem_top - 8) as usize].rh() as usize].rh();
loop {
let t25 = (q + HEIGHT_OFFSET) as usize;
let t26 = self.mem[(q + WIDTH_OFFSET) as usize].int();
self.mem[t25].set_int(t26);
self.mem[(q + WIDTH_OFFSET) as usize].set_int(0);
q = self.mem[self.mem[q as usize].rh() as usize].rh();
if q == 0 { break; } }
p = self.vpackage(self.mem[(self.size.mem_top - 8) as usize].rh(), self.save_stack[(self.save_ptr + 1) as usize].int(), self.save_stack[(self.save_ptr + 0) as usize].int(), 1073741823);
q = self.mem[self.mem[(self.size.mem_top - 8) as usize].rh() as usize].rh();
loop {
let t28 = (q + WIDTH_OFFSET) as usize;
let t29 = self.mem[(q + HEIGHT_OFFSET) as usize].int();
self.mem[t28].set_int(t29);
self.mem[(q + HEIGHT_OFFSET) as usize].set_int(0);
q = self.mem[self.mem[q as usize].rh() as usize].rh();
if q == 0 { break; } }
}
self.pack_begin_line = 0;
q = self.mem[self.cur_list.head_field as usize].rh();
s = self.cur_list.head_field;
while q != 0 {
if !(q >= self.hi_mem_min) {
if self.mem[q as usize].b0() == UNSET_NODE {
if self.cur_list.mode_field == (-VMODE) {
self.mem[q as usize].set_b0(HLIST_NODE);
let t32 = (q + WIDTH_OFFSET) as usize;
let t33 = self.mem[(p + WIDTH_OFFSET) as usize].int();
self.mem[t32].set_int(t33);
if self.nest[(self.nest_ptr - 1) as usize].mode_field == MMODE {
self.mem[q as usize].set_b1(DLIST + MIN_QUARTERWORD);
}
} else {
self.mem[q as usize].set_b0(VLIST_NODE);
let t36 = (q + HEIGHT_OFFSET) as usize;
let t37 = self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t36].set_int(t37);
}
let t38 = (q + LIST_OFFSET) as usize;
let t39 = self.mem[(p + LIST_OFFSET) as usize].b1();
self.mem[t38].set_b1(t39);
let t40 = (q + LIST_OFFSET) as usize;
let t41 = self.mem[(p + LIST_OFFSET) as usize].b0();
self.mem[t40].set_b0(t41);
let t42 = (q + GLUE_OFFSET) as usize;
let t43 = self.mem[(p + GLUE_OFFSET) as usize].gr();
self.mem[t42].set_gr(t43);
self.mem[(q + 4) as usize].set_int(o);
r = self.mem[self.mem[(q + LIST_OFFSET) as usize].rh() as usize].rh();
s = self.mem[self.mem[(p + LIST_OFFSET) as usize].rh() as usize].rh();
loop {
n = self.mem[r as usize].b1();
t = self.mem[(s + WIDTH_OFFSET) as usize].int();
w = t;
u = self.size.mem_top - 4;
self.mem[r as usize].set_b1(0 + MIN_QUARTERWORD);
while n > MIN_QUARTERWORD {
n = n - 1;
s = self.mem[s as usize].rh();
v = self.mem[(s + 1) as usize].lh();
let t46 = self.new_glue(v);
let t47 = u as usize;
self.mem[t47].set_rh(t46);
u = self.mem[u as usize].rh();
self.mem[u as usize].set_b1(TAB_SKIP_CODE + 1);
t = t + self.mem[(v + WIDTH_OFFSET) as usize].int();
if self.mem[(p + LIST_OFFSET) as usize].b0() == STRETCHING {
if self.mem[v as usize].b0() == self.mem[(p + LIST_OFFSET) as usize].b1() {
t = t + round(self.mem[(p + GLUE_OFFSET) as usize].gr() * f64::from(self.mem[(v + 2) as usize].int()));
}
} else {
if self.mem[(p + LIST_OFFSET) as usize].b0() == SHRINKING {
if self.mem[v as usize].b1() == self.mem[(p + LIST_OFFSET) as usize].b1() {
t = t - round(self.mem[(p + GLUE_OFFSET) as usize].gr() * f64::from(self.mem[(v + 3) as usize].int()));
}
}
}
s = self.mem[s as usize].rh();
let t49 = self.new_null_box();
let t50 = u as usize;
self.mem[t50].set_rh(t49);
u = self.mem[u as usize].rh();
t = t + self.mem[(s + WIDTH_OFFSET) as usize].int();
if self.cur_list.mode_field == (-VMODE) {
let t51 = (u + WIDTH_OFFSET) as usize;
let t52 = self.mem[(s + WIDTH_OFFSET) as usize].int();
self.mem[t51].set_int(t52);
} else {
self.mem[u as usize].set_b0(VLIST_NODE);
let t54 = (u + HEIGHT_OFFSET) as usize;
let t55 = self.mem[(s + WIDTH_OFFSET) as usize].int();
self.mem[t54].set_int(t55);
}
}
if self.cur_list.mode_field == (-VMODE) {
let t56 = (r + HEIGHT_OFFSET) as usize;
let t57 = self.mem[(q + HEIGHT_OFFSET) as usize].int();
self.mem[t56].set_int(t57);
let t58 = (r + DEPTH_OFFSET) as usize;
let t59 = self.mem[(q + DEPTH_OFFSET) as usize].int();
self.mem[t58].set_int(t59);
if t == self.mem[(r + WIDTH_OFFSET) as usize].int() {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + LIST_OFFSET) as usize].set_b1(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
} else {
if t > self.mem[(r + WIDTH_OFFSET) as usize].int() {
self.mem[(r + LIST_OFFSET) as usize].set_b0(STRETCHING);
if self.mem[(r + GLUE_OFFSET) as usize].int() == 0 {
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
} else {
let t65 = (r + GLUE_OFFSET) as usize;
let t66 = f64::from((t - self.mem[(r + WIDTH_OFFSET) as usize].int())) / f64::from(self.mem[(r + GLUE_OFFSET) as usize].int());
self.mem[t65].set_gr(t66);
}
} else {
let t67 = (r + LIST_OFFSET) as usize;
let t68 = self.mem[(r + LIST_OFFSET) as usize].b0();
self.mem[t67].set_b1(t68);
self.mem[(r + LIST_OFFSET) as usize].set_b0(SHRINKING);
if self.mem[(r + 4) as usize].int() == 0 {
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
} else {
if (self.mem[(r + LIST_OFFSET) as usize].b1() == NORMAL) && ((self.mem[(r + WIDTH_OFFSET) as usize].int() - t) > self.mem[(r + 4) as usize].int()) {
self.mem[(r + GLUE_OFFSET) as usize].set_gr(1.0);
} else {
let t72 = (r + GLUE_OFFSET) as usize;
let t73 = f64::from((self.mem[(r + WIDTH_OFFSET) as usize].int() - t)) / f64::from(self.mem[(r + 4) as usize].int());
self.mem[t72].set_gr(t73);
}
}
}
}
self.mem[(r + WIDTH_OFFSET) as usize].set_int(w);
self.mem[r as usize].set_b0(HLIST_NODE);
} else {
let t76 = (r + WIDTH_OFFSET) as usize;
let t77 = self.mem[(q + WIDTH_OFFSET) as usize].int();
self.mem[t76].set_int(t77);
if t == self.mem[(r + HEIGHT_OFFSET) as usize].int() {
self.mem[(r + LIST_OFFSET) as usize].set_b0(NORMAL);
self.mem[(r + LIST_OFFSET) as usize].set_b1(NORMAL);
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
} else {
if t > self.mem[(r + HEIGHT_OFFSET) as usize].int() {
self.mem[(r + LIST_OFFSET) as usize].set_b0(STRETCHING);
if self.mem[(r + GLUE_OFFSET) as usize].int() == 0 {
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
} else {
let t83 = (r + GLUE_OFFSET) as usize;
let t84 = f64::from((t - self.mem[(r + HEIGHT_OFFSET) as usize].int())) / f64::from(self.mem[(r + GLUE_OFFSET) as usize].int());
self.mem[t83].set_gr(t84);
}
} else {
let t85 = (r + LIST_OFFSET) as usize;
let t86 = self.mem[(r + LIST_OFFSET) as usize].b0();
self.mem[t85].set_b1(t86);
self.mem[(r + LIST_OFFSET) as usize].set_b0(SHRINKING);
if self.mem[(r + 4) as usize].int() == 0 {
self.mem[(r + GLUE_OFFSET) as usize].set_gr(0.0);
} else {
if (self.mem[(r + LIST_OFFSET) as usize].b1() == NORMAL) && ((self.mem[(r + HEIGHT_OFFSET) as usize].int() - t) > self.mem[(r + 4) as usize].int()) {
self.mem[(r + GLUE_OFFSET) as usize].set_gr(1.0);
} else {
let t90 = (r + GLUE_OFFSET) as usize;
let t91 = f64::from((self.mem[(r + HEIGHT_OFFSET) as usize].int() - t)) / f64::from(self.mem[(r + 4) as usize].int());
self.mem[t90].set_gr(t91);
}
}
}
}
self.mem[(r + HEIGHT_OFFSET) as usize].set_int(w);
self.mem[r as usize].set_b0(VLIST_NODE);
}
self.mem[(r + 4) as usize].set_int(0);
if u != (self.size.mem_top - 4) {
let t95 = u as usize;
let t96 = self.mem[r as usize].rh();
self.mem[t95].set_rh(t96);
let t97 = r as usize;
let t98 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t97].set_rh(t98);
r = u;
}
r = self.mem[self.mem[r as usize].rh() as usize].rh();
s = self.mem[self.mem[s as usize].rh() as usize].rh();
if r == 0 { break; } }
} else {
if self.mem[q as usize].b0() == RULE_NODE {
if self.mem[(q + WIDTH_OFFSET) as usize].int() == (-1073741824) {
let t99 = (q + WIDTH_OFFSET) as usize;
let t100 = self.mem[(p + WIDTH_OFFSET) as usize].int();
self.mem[t99].set_int(t100);
}
if self.mem[(q + HEIGHT_OFFSET) as usize].int() == (-1073741824) {
let t101 = (q + HEIGHT_OFFSET) as usize;
let t102 = self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t101].set_int(t102);
}
if self.mem[(q + DEPTH_OFFSET) as usize].int() == (-1073741824) {
let t103 = (q + DEPTH_OFFSET) as usize;
let t104 = self.mem[(p + DEPTH_OFFSET) as usize].int();
self.mem[t103].set_int(t104);
}
if o != 0 {
r = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(0);
q = self.hpack(q, 0, ADDITIONAL);
self.mem[(q + 4) as usize].set_int(o);
self.mem[q as usize].set_rh(r);
self.mem[s as usize].set_rh(q);
}
}
}
}
s = q;
q = self.mem[q as usize].rh();
}
self.flush_node_list(p);
self.pop_alignment();
aux_save = self.cur_list.aux_field;
p = self.mem[self.cur_list.head_field as usize].rh();
q = self.cur_list.tail_field;
self.pop_nest();
if self.cur_list.mode_field == MMODE {
self.do_assignments();
if self.cur_cmd != MATH_SHIFT {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1183);
self.help_ptr = 2;
self.help_line[1] = 907;
self.help_line[0] = 908;
self.back_error();
} else {
self.get_x_token();
if self.cur_cmd != MATH_SHIFT {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1179);
self.help_ptr = 2;
self.help_line[1] = 1180;
self.help_line[0] = 1181;
self.back_error();
}
}
self.flush_node_list(self.cur_list.etex_aux_field);
self.pop_nest();
let t113 = self.new_penalty(self.eqtb[(INT_BASE + PRE_DISPLAY_PENALTY_CODE - ACTIVE_BASE) as usize].int());
let t114 = self.cur_list.tail_field as usize;
self.mem[t114].set_rh(t113);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t115 = self.new_param_glue(ABOVE_DISPLAY_SKIP_CODE);
let t116 = self.cur_list.tail_field as usize;
self.mem[t116].set_rh(t115);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t117 = self.cur_list.tail_field as usize;
self.mem[t117].set_rh(p);
if p != 0 {
self.cur_list.tail_field = q;
}
let t118 = self.new_penalty(self.eqtb[(INT_BASE + POST_DISPLAY_PENALTY_CODE - ACTIVE_BASE) as usize].int());
let t119 = self.cur_list.tail_field as usize;
self.mem[t119].set_rh(t118);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t120 = self.new_param_glue(BELOW_DISPLAY_SKIP_CODE);
let t121 = self.cur_list.tail_field as usize;
self.mem[t121].set_rh(t120);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.cur_list.aux_field.set_int(aux_save.int());
self.resume_after_display();
} else {
self.cur_list.aux_field = aux_save;
let t122 = self.cur_list.tail_field as usize;
self.mem[t122].set_rh(p);
if p != 0 {
self.cur_list.tail_field = q;
}
if self.cur_list.mode_field == VMODE {
self.build_page();
}
}
}

pub fn finite_shrink(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
if self.no_shrink_error_yet {
self.no_shrink_error_yet = false;
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.end_diagnostic(true);
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(929);
self.help_ptr = 5;
self.help_line[4] = 930;
self.help_line[3] = 931;
self.help_line[2] = 932;
self.help_line[1] = 933;
self.help_line[0] = 934;
self.error();
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
}
}
q = self.new_spec(p);
self.mem[q as usize].set_b1(NORMAL);
self.delete_glue_ref(p);
result = q;
result }

pub fn try_break(&mut self, mut pi: i32, mut break_type: i32) {
let mut r: i32 = Default::default();
let mut prev_r: i32 = Default::default();
let mut old_l: i32 = Default::default();
let mut no_break_yet: bool = Default::default();
let mut prev_prev_r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut q: i32 = Default::default();
let mut v: i32 = Default::default();
let mut t: i32 = Default::default();
let mut f: i32 = Default::default();
let mut l: i32 = Default::default();
let mut node_r_stays_active: bool = Default::default();
let mut line_width: i32 = Default::default();
let mut fit_class: i32 = Default::default();
let mut b: i32 = Default::default();
let mut d: i32 = Default::default();
let mut artificial_demerits: bool = Default::default();
let mut save_link: i32 = Default::default();
let mut shortfall: i32 = Default::default();
let mut g: i32 = Default::default();
'exit_on1: {
if pi.abs() >= INF_PENALTY {
if pi > 0 {
break 'exit_on1;
} else {
pi = EJECT_PENALTY;
}
}
no_break_yet = true;
prev_r = self.size.mem_top - 7;
old_l = 0;
let t2 = 0;
let t3 = self.active_width[0];
self.cur_active_width[t2] = t3;
let t4 = 1;
let t5 = self.active_width[1];
self.cur_active_width[t4] = t5;
let t6 = 2;
let t7 = self.active_width[2];
self.cur_active_width[t6] = t7;
let t8 = 3;
let t9 = self.active_width[3];
self.cur_active_width[t8] = t9;
let t10 = 4;
let t11 = self.active_width[4];
self.cur_active_width[t10] = t11;
let t12 = 5;
let t13 = self.active_width[5];
self.cur_active_width[t12] = t13;
let t14 = 6;
let t15 = self.active_width[6];
self.cur_active_width[t14] = t15;
let t16 = 7;
let t17 = self.active_width[7];
self.cur_active_width[t16] = t17;
loop {
'continue_again18: loop {
r = self.mem[prev_r as usize].rh();
if self.mem[r as usize].b0() == DELTA_NODE {
let t19 = 0;
let t20 = self.cur_active_width[0] + self.mem[(r + 1) as usize].int();
self.cur_active_width[t19] = t20;
let t21 = 1;
let t22 = self.cur_active_width[1] + self.mem[(r + 2) as usize].int();
self.cur_active_width[t21] = t22;
let t23 = 2;
let t24 = self.cur_active_width[2] + self.mem[(r + 3) as usize].int();
self.cur_active_width[t23] = t24;
let t25 = 3;
let t26 = self.cur_active_width[3] + self.mem[(r + 4) as usize].int();
self.cur_active_width[t25] = t26;
let t27 = 4;
let t28 = self.cur_active_width[4] + self.mem[(r + 5) as usize].int();
self.cur_active_width[t27] = t28;
let t29 = 5;
let t30 = self.cur_active_width[5] + self.mem[(r + 6) as usize].int();
self.cur_active_width[t29] = t30;
let t31 = 6;
let t32 = self.cur_active_width[6] + self.mem[(r + 7) as usize].int();
self.cur_active_width[t31] = t32;
let t33 = 7;
let t34 = self.cur_active_width[7] + self.mem[(r + 8) as usize].int();
self.cur_active_width[t33] = t34;
prev_prev_r = prev_r;
prev_r = r;
continue 'continue_again18;
}
l = self.mem[(r + 1) as usize].lh();
if l > old_l {
if (self.minimum_demerits < 1073741823) && ((old_l != self.easy_line) || (r == (self.size.mem_top - 7))) {
if no_break_yet {
no_break_yet = false;
let t36 = 0;
let t37 = self.background[0];
self.break_width[t36] = t37;
let t38 = 1;
let t39 = self.background[1];
self.break_width[t38] = t39;
let t40 = 2;
let t41 = self.background[2];
self.break_width[t40] = t41;
let t42 = 3;
let t43 = self.background[3];
self.break_width[t42] = t43;
let t44 = 4;
let t45 = self.background[4];
self.break_width[t44] = t45;
let t46 = 5;
let t47 = self.background[5];
self.break_width[t46] = t47;
let t48 = 6;
let t49 = self.background[6];
self.break_width[t48] = t49;
let t50 = 7;
let t51 = self.background[7];
self.break_width[t50] = t51;
s = self.cur_p;
if break_type > UNHYPHENATED {
if self.cur_p != 0 {
t = self.mem[self.cur_p as usize].b1();
v = self.cur_p;
s = self.mem[(self.cur_p + 1) as usize].rh();
while t > 0 {
t = t - 1;
v = self.mem[v as usize].rh();
if v >= self.hi_mem_min {
f = self.mem[v as usize].b0();
let t52 = 0;
let t53 = self.break_width[0] - self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[v as usize].b1()) as usize].b0()) as usize].int();
self.break_width[t52] = t53;
} else {
match self.mem[v as usize].b0() {
6 => { // ligature_node
f = self.mem[(v + 1) as usize].b0();
let t54 = 0;
let t55 = self.break_width[0] - self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[(v + 1) as usize].b1()) as usize].b0()) as usize].int();
self.break_width[t54] = t55;
}
0 | 1 | 2 | 11 => { // hlist_node, vlist_node, rule_node, kern_node
let t56 = 0;
let t57 = self.break_width[0] - self.mem[(v + WIDTH_OFFSET) as usize].int();
self.break_width[t56] = t57;
}
_ => {
self.confusion(935);
}
}
}
if self.spreading {
self.ltx_spread(3, v);
}
}
while s != 0 {
if s >= self.hi_mem_min {
f = self.mem[s as usize].b0();
let t58 = 0;
let t59 = self.break_width[0] + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[s as usize].b1()) as usize].b0()) as usize].int();
self.break_width[t58] = t59;
} else {
match self.mem[s as usize].b0() {
6 => { // ligature_node
f = self.mem[(s + 1) as usize].b0();
let t60 = 0;
let t61 = self.break_width[0] + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[(s + 1) as usize].b1()) as usize].b0()) as usize].int();
self.break_width[t60] = t61;
}
0 | 1 | 2 | 11 => { // hlist_node, vlist_node, rule_node, kern_node
let t62 = 0;
let t63 = self.break_width[0] + self.mem[(s + WIDTH_OFFSET) as usize].int();
self.break_width[t62] = t63;
}
_ => {
self.confusion(936);
}
}
}
if self.spreading {
self.ltx_spread(1, s);
}
s = self.mem[s as usize].rh();
}
let t64 = 0;
let t65 = self.break_width[0] + self.disc_width;
self.break_width[t64] = t65;
let t66 = 6;
let t67 = self.break_width[6] + self.disc_stretch;
self.break_width[t66] = t67;
let t68 = 7;
let t69 = self.break_width[7] + self.disc_shrink;
self.break_width[t68] = t69;
if self.mem[(self.cur_p + 1) as usize].rh() == 0 {
s = self.mem[v as usize].rh();
}
}
}
'done_on35: {
while s != 0 {
if s >= self.hi_mem_min {
break 'done_on35;
}
match self.mem[s as usize].b0() {
10 => { // glue_node
v = self.mem[(s + 1) as usize].lh();
let t70 = 0;
let t71 = self.break_width[0] - self.mem[(v + WIDTH_OFFSET) as usize].int();
self.break_width[t70] = t71;
let t72 = (2 + self.mem[v as usize].b0() - 1) as usize;
let t73 = self.break_width[(2 + self.mem[v as usize].b0() - 1) as usize] - self.mem[(v + 2) as usize].int();
self.break_width[t72] = t73;
let t74 = 5;
let t75 = self.break_width[5] - self.mem[(v + 3) as usize].int();
self.break_width[t74] = t75;
}
12 => { // penalty_node
}
9 => { // math_node
let t76 = 0;
let t77 = self.break_width[0] - self.mem[(s + WIDTH_OFFSET) as usize].int();
self.break_width[t76] = t77;
}
11 => { // kern_node
if self.mem[s as usize].b1() != EXPLICIT {
break 'done_on35;
} else {
let t78 = 0;
let t79 = self.break_width[0] - self.mem[(s + WIDTH_OFFSET) as usize].int();
self.break_width[t78] = t79;
}
}
_ => {
break 'done_on35;
}
}
s = self.mem[s as usize].rh();
}
}
}
if self.mem[prev_r as usize].b0() == DELTA_NODE {
let t80 = (prev_r + 1) as usize;
let t81 = (self.mem[(prev_r + 1) as usize].int() - self.cur_active_width[0]) + self.break_width[0];
self.mem[t80].set_int(t81);
let t82 = (prev_r + 2) as usize;
let t83 = (self.mem[(prev_r + 2) as usize].int() - self.cur_active_width[1]) + self.break_width[1];
self.mem[t82].set_int(t83);
let t84 = (prev_r + 3) as usize;
let t85 = (self.mem[(prev_r + 3) as usize].int() - self.cur_active_width[2]) + self.break_width[2];
self.mem[t84].set_int(t85);
let t86 = (prev_r + 4) as usize;
let t87 = (self.mem[(prev_r + 4) as usize].int() - self.cur_active_width[3]) + self.break_width[3];
self.mem[t86].set_int(t87);
let t88 = (prev_r + 5) as usize;
let t89 = (self.mem[(prev_r + 5) as usize].int() - self.cur_active_width[4]) + self.break_width[4];
self.mem[t88].set_int(t89);
let t90 = (prev_r + 6) as usize;
let t91 = (self.mem[(prev_r + 6) as usize].int() - self.cur_active_width[5]) + self.break_width[5];
self.mem[t90].set_int(t91);
let t92 = (prev_r + 7) as usize;
let t93 = (self.mem[(prev_r + 7) as usize].int() - self.cur_active_width[6]) + self.break_width[6];
self.mem[t92].set_int(t93);
let t94 = (prev_r + 8) as usize;
let t95 = (self.mem[(prev_r + 8) as usize].int() - self.cur_active_width[7]) + self.break_width[7];
self.mem[t94].set_int(t95);
} else {
if prev_r == (self.size.mem_top - 7) {
let t96 = 0;
let t97 = self.break_width[0];
self.active_width[t96] = t97;
let t98 = 1;
let t99 = self.break_width[1];
self.active_width[t98] = t99;
let t100 = 2;
let t101 = self.break_width[2];
self.active_width[t100] = t101;
let t102 = 3;
let t103 = self.break_width[3];
self.active_width[t102] = t103;
let t104 = 4;
let t105 = self.break_width[4];
self.active_width[t104] = t105;
let t106 = 5;
let t107 = self.break_width[5];
self.active_width[t106] = t107;
let t108 = 6;
let t109 = self.break_width[6];
self.active_width[t108] = t109;
let t110 = 7;
let t111 = self.break_width[7];
self.active_width[t110] = t111;
} else {
q = self.get_node(DELTA_NODE_SIZE);
self.mem[q as usize].set_rh(r);
self.mem[q as usize].set_b0(DELTA_NODE);
self.mem[q as usize].set_b1(0);
let t115 = (q + 1) as usize;
let t116 = self.break_width[0] - self.cur_active_width[0];
self.mem[t115].set_int(t116);
let t117 = (q + 2) as usize;
let t118 = self.break_width[1] - self.cur_active_width[1];
self.mem[t117].set_int(t118);
let t119 = (q + 3) as usize;
let t120 = self.break_width[2] - self.cur_active_width[2];
self.mem[t119].set_int(t120);
let t121 = (q + 4) as usize;
let t122 = self.break_width[3] - self.cur_active_width[3];
self.mem[t121].set_int(t122);
let t123 = (q + 5) as usize;
let t124 = self.break_width[4] - self.cur_active_width[4];
self.mem[t123].set_int(t124);
let t125 = (q + 6) as usize;
let t126 = self.break_width[5] - self.cur_active_width[5];
self.mem[t125].set_int(t126);
let t127 = (q + 7) as usize;
let t128 = self.break_width[6] - self.cur_active_width[6];
self.mem[t127].set_int(t128);
let t129 = (q + 8) as usize;
let t130 = self.break_width[7] - self.cur_active_width[7];
self.mem[t129].set_int(t130);
self.mem[prev_r as usize].set_rh(q);
prev_prev_r = prev_r;
prev_r = q;
}
}
if self.eqtb[(INT_BASE + ADJ_DEMERITS_CODE - ACTIVE_BASE) as usize].int().abs() >= (1073741823 - self.minimum_demerits) {
self.minimum_demerits = 1073741823 - 1;
} else {
self.minimum_demerits = self.minimum_demerits + self.eqtb[(INT_BASE + ADJ_DEMERITS_CODE - ACTIVE_BASE) as usize].int().abs();
}
for t132 in VERY_LOOSE_FIT..=TIGHT_FIT { fit_class = t132;
if self.minimal_demerits[(fit_class - VERY_LOOSE_FIT) as usize] <= self.minimum_demerits {
q = self.get_node(PASSIVE_NODE_SIZE);
let t133 = q as usize;
let t134 = self.passive;
self.mem[t133].set_rh(t134);
self.passive = q;
let t135 = (q + 1) as usize;
let t136 = self.cur_p;
self.mem[t135].set_rh(t136);
self.pass_number = self.pass_number + 1;
let t137 = q as usize;
let t138 = self.pass_number;
self.mem[t137].set_lh(t138);
let t139 = (q + 1) as usize;
let t140 = self.best_place[(fit_class - VERY_LOOSE_FIT) as usize];
self.mem[t139].set_lh(t140);
q = self.get_node(self.active_node_size);
let t141 = (q + 1) as usize;
let t142 = self.passive;
self.mem[t141].set_rh(t142);
let t143 = (q + 1) as usize;
let t144 = self.best_pl_line[(fit_class - VERY_LOOSE_FIT) as usize] + 1;
self.mem[t143].set_lh(t144);
self.mem[q as usize].set_b1(fit_class);
self.mem[q as usize].set_b0(break_type);
let t147 = (q + 2) as usize;
let t148 = self.minimal_demerits[(fit_class - VERY_LOOSE_FIT) as usize];
self.mem[t147].set_int(t148);
if self.do_last_line_fit {
let t149 = (q + 3) as usize;
let t150 = self.best_pl_short[(fit_class - VERY_LOOSE_FIT) as usize];
self.mem[t149].set_int(t150);
let t151 = (q + 4) as usize;
let t152 = self.best_pl_glue[(fit_class - VERY_LOOSE_FIT) as usize];
self.mem[t151].set_int(t152);
}
self.mem[q as usize].set_rh(r);
self.mem[prev_r as usize].set_rh(q);
prev_r = q;
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.print_nl(937);
self.print_int(self.mem[self.passive as usize].lh());
self.print(938);
self.print_int(self.mem[(q + 1) as usize].lh() - 1);
self.print_char(46);
self.print_int(fit_class);
if break_type == HYPHENATED {
self.print_char(45);
}
self.print(939);
self.print_int(self.mem[(q + 2) as usize].int());
if self.do_last_line_fit {
self.print(1405);
self.print_scaled(self.mem[(q + 3) as usize].int());
if self.cur_p == 0 {
self.print(1406);
} else {
self.print(1008);
}
self.print_scaled(self.mem[(q + 4) as usize].int());
}
self.print(940);
if self.mem[(self.passive + 1) as usize].lh() == 0 {
self.print_char(48);
} else {
self.print_int(self.mem[self.mem[(self.passive + 1) as usize].lh() as usize].lh());
}
}
}
self.minimal_demerits[(fit_class - VERY_LOOSE_FIT) as usize] = 1073741823;
}
self.minimum_demerits = 1073741823;
if r != (self.size.mem_top - 7) {
q = self.get_node(DELTA_NODE_SIZE);
self.mem[q as usize].set_rh(r);
self.mem[q as usize].set_b0(DELTA_NODE);
self.mem[q as usize].set_b1(0);
let t159 = (q + 1) as usize;
let t160 = self.cur_active_width[0] - self.break_width[0];
self.mem[t159].set_int(t160);
let t161 = (q + 2) as usize;
let t162 = self.cur_active_width[1] - self.break_width[1];
self.mem[t161].set_int(t162);
let t163 = (q + 3) as usize;
let t164 = self.cur_active_width[2] - self.break_width[2];
self.mem[t163].set_int(t164);
let t165 = (q + 4) as usize;
let t166 = self.cur_active_width[3] - self.break_width[3];
self.mem[t165].set_int(t166);
let t167 = (q + 5) as usize;
let t168 = self.cur_active_width[4] - self.break_width[4];
self.mem[t167].set_int(t168);
let t169 = (q + 6) as usize;
let t170 = self.cur_active_width[5] - self.break_width[5];
self.mem[t169].set_int(t170);
let t171 = (q + 7) as usize;
let t172 = self.cur_active_width[6] - self.break_width[6];
self.mem[t171].set_int(t172);
let t173 = (q + 8) as usize;
let t174 = self.cur_active_width[7] - self.break_width[7];
self.mem[t173].set_int(t174);
self.mem[prev_r as usize].set_rh(q);
prev_prev_r = prev_r;
prev_r = q;
}
}
if r == (self.size.mem_top - 7) {
break 'exit_on1;
}
if l > self.easy_line {
line_width = self.second_width;
old_l = 268435455 - 1;
} else {
old_l = l;
if l > self.last_special_line {
line_width = self.second_width;
} else {
if self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() == 0 {
line_width = self.first_width;
} else {
line_width = self.mem[(self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * l)) as usize].int();
}
}
}
}
artificial_demerits = false;
shortfall = line_width - self.cur_active_width[0];
if self.spreading || self.protruding {
shortfall = self.ltx_shortfall(shortfall, r);
}
'found_on176: {
if shortfall > 0 {
if ((self.cur_active_width[2] != 0) || (self.cur_active_width[3] != 0)) || (self.cur_active_width[4] != 0) {
if self.do_last_line_fit {
if self.cur_p == 0 {
'not_found_on177: {
if (self.mem[(r + 3) as usize].int() == 0) || (self.mem[(r + 4) as usize].int() <= 0) {
break 'not_found_on177;
}
if ((self.cur_active_width[2] != self.fill_width[0]) || (self.cur_active_width[3] != self.fill_width[1])) || (self.cur_active_width[4] != self.fill_width[2]) {
break 'not_found_on177;
}
if self.mem[(r + 3) as usize].int() > 0 {
g = self.cur_active_width[1];
} else {
g = self.cur_active_width[5];
}
if g <= 0 {
break 'not_found_on177;
}
self.arith_error = false;
g = self.fract(g, self.mem[(r + 3) as usize].int(), self.mem[(r + 4) as usize].int(), 1073741823);
if self.eqtb[(INT_BASE + LAST_LINE_FIT_CODE - ACTIVE_BASE) as usize].int() < 1000 {
g = self.fract(g, self.eqtb[(INT_BASE + LAST_LINE_FIT_CODE - ACTIVE_BASE) as usize].int(), 1000, 1073741823);
}
if self.arith_error {
if self.mem[(r + 3) as usize].int() > 0 {
g = 1073741823;
} else {
g = -1073741823;
}
}
if g > 0 {
if g > shortfall {
g = shortfall;
}
if g > 7230584 {
if self.cur_active_width[1] < 1663497 {
b = INF_BAD;
fit_class = VERY_LOOSE_FIT;
break 'found_on176;
}
}
b = self.badness(g, self.cur_active_width[1]);
if b > 12 {
if b > 99 {
fit_class = VERY_LOOSE_FIT;
} else {
fit_class = LOOSE_FIT;
}
} else {
fit_class = DECENT_FIT;
}
break 'found_on176;
} else {
if g < 0 {
if (-g) > self.cur_active_width[5] {
g = -self.cur_active_width[5];
}
b = self.badness(-g, self.cur_active_width[5]);
if b > 12 {
fit_class = TIGHT_FIT;
} else {
fit_class = DECENT_FIT;
}
break 'found_on176;
}
}
}
}
shortfall = 0;
}
b = 0;
fit_class = DECENT_FIT;
} else {
'done1_on178: {
if shortfall > 7230584 {
if self.cur_active_width[1] < 1663497 {
b = INF_BAD;
fit_class = VERY_LOOSE_FIT;
break 'done1_on178;
}
}
b = self.badness(shortfall, self.cur_active_width[1]);
if b > 12 {
if b > 99 {
fit_class = VERY_LOOSE_FIT;
} else {
fit_class = LOOSE_FIT;
}
} else {
fit_class = DECENT_FIT;
}
}
}
} else {
if (-shortfall) > self.cur_active_width[5] {
b = INF_BAD + 1;
} else {
b = self.badness(-shortfall, self.cur_active_width[5]);
}
if b > 12 {
fit_class = TIGHT_FIT;
} else {
fit_class = DECENT_FIT;
}
}
if self.do_last_line_fit {
if self.cur_p == 0 {
shortfall = 0;
}
if shortfall > 0 {
g = self.cur_active_width[1];
} else {
if shortfall < 0 {
g = self.cur_active_width[5];
} else {
g = 0;
}
}
}
}
'deactivate_on176: {
if (b > INF_BAD) || (pi == EJECT_PENALTY) {
if ((self.final_pass && (self.minimum_demerits == 1073741823)) && (self.mem[r as usize].rh() == (self.size.mem_top - 7))) && (prev_r == (self.size.mem_top - 7)) {
artificial_demerits = true;
} else {
if b > self.threshold {
break 'deactivate_on176;
}
}
node_r_stays_active = false;
} else {
prev_r = r;
if b > self.threshold {
continue 'continue_again18;
}
node_r_stays_active = true;
}
if artificial_demerits {
d = 0;
} else {
d = self.eqtb[(INT_BASE + LINE_PENALTY_CODE - ACTIVE_BASE) as usize].int() + b;
if d.abs() >= 10000 {
d = 100000000;
} else {
d = d * d;
}
if pi != 0 {
if pi > 0 {
d = d + (pi * pi);
} else {
if pi > EJECT_PENALTY {
d = d - (pi * pi);
}
}
}
if (break_type == HYPHENATED) && (self.mem[r as usize].b0() == HYPHENATED) {
if self.cur_p != 0 {
d = d + self.eqtb[(INT_BASE + DOUBLE_HYPHEN_DEMERITS_CODE - ACTIVE_BASE) as usize].int();
} else {
d = d + self.eqtb[(INT_BASE + FINAL_HYPHEN_DEMERITS_CODE - ACTIVE_BASE) as usize].int();
}
}
if (fit_class - self.mem[r as usize].b1()).abs() > 1 {
d = d + self.eqtb[(INT_BASE + ADJ_DEMERITS_CODE - ACTIVE_BASE) as usize].int();
}
}
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
if self.printed_node != self.cur_p {
self.print_nl(339);
if self.cur_p == 0 {
self.short_display(self.mem[self.printed_node as usize].rh());
} else {
save_link = self.mem[self.cur_p as usize].rh();
let t179 = self.cur_p as usize;
self.mem[t179].set_rh(0);
self.print_nl(339);
self.short_display(self.mem[self.printed_node as usize].rh());
let t180 = self.cur_p as usize;
self.mem[t180].set_rh(save_link);
}
self.printed_node = self.cur_p;
}
self.print_nl(64);
if self.cur_p == 0 {
self.print_esc(606);
} else {
if self.mem[self.cur_p as usize].b0() != GLUE_NODE {
if self.mem[self.cur_p as usize].b0() == PENALTY_NODE {
self.print_esc(535);
} else {
if self.mem[self.cur_p as usize].b0() == DISC_NODE {
self.print_esc(354);
} else {
if self.mem[self.cur_p as usize].b0() == KERN_NODE {
self.print_esc(341);
} else {
self.print_esc(348);
}
}
}
}
}
self.print(941);
if self.mem[(r + 1) as usize].rh() == 0 {
self.print_char(48);
} else {
self.print_int(self.mem[self.mem[(r + 1) as usize].rh() as usize].lh());
}
self.print(942);
if b > INF_BAD {
self.print_char(42);
} else {
self.print_int(b);
}
self.print(943);
self.print_int(pi);
self.print(944);
if artificial_demerits {
self.print_char(42);
} else {
self.print_int(d);
}
}
d = d + self.mem[(r + 2) as usize].int();
if d <= self.minimal_demerits[(fit_class - VERY_LOOSE_FIT) as usize] {
self.minimal_demerits[(fit_class - VERY_LOOSE_FIT) as usize] = d;
let t182 = (fit_class - VERY_LOOSE_FIT) as usize;
let t183 = self.mem[(r + 1) as usize].rh();
self.best_place[t182] = t183;
self.best_pl_line[(fit_class - VERY_LOOSE_FIT) as usize] = l;
if self.do_last_line_fit {
self.best_pl_short[(fit_class - VERY_LOOSE_FIT) as usize] = shortfall;
let t186 = (fit_class - VERY_LOOSE_FIT) as usize;
self.best_pl_glue[t186] = g;
}
if d < self.minimum_demerits {
self.minimum_demerits = d;
}
}
if node_r_stays_active {
continue 'continue_again18;
}
}
let t187 = prev_r as usize;
let t188 = self.mem[r as usize].rh();
self.mem[t187].set_rh(t188);
self.free_node(r, self.active_node_size);
if prev_r == (self.size.mem_top - 7) {
r = self.mem[(self.size.mem_top - 7) as usize].rh();
if self.mem[r as usize].b0() == DELTA_NODE {
let t189 = 0;
let t190 = self.active_width[0] + self.mem[(r + 1) as usize].int();
self.active_width[t189] = t190;
let t191 = 1;
let t192 = self.active_width[1] + self.mem[(r + 2) as usize].int();
self.active_width[t191] = t192;
let t193 = 2;
let t194 = self.active_width[2] + self.mem[(r + 3) as usize].int();
self.active_width[t193] = t194;
let t195 = 3;
let t196 = self.active_width[3] + self.mem[(r + 4) as usize].int();
self.active_width[t195] = t196;
let t197 = 4;
let t198 = self.active_width[4] + self.mem[(r + 5) as usize].int();
self.active_width[t197] = t198;
let t199 = 5;
let t200 = self.active_width[5] + self.mem[(r + 6) as usize].int();
self.active_width[t199] = t200;
let t201 = 6;
let t202 = self.active_width[6] + self.mem[(r + 7) as usize].int();
self.active_width[t201] = t202;
let t203 = 7;
let t204 = self.active_width[7] + self.mem[(r + 8) as usize].int();
self.active_width[t203] = t204;
let t205 = 0;
let t206 = self.active_width[0];
self.cur_active_width[t205] = t206;
let t207 = 1;
let t208 = self.active_width[1];
self.cur_active_width[t207] = t208;
let t209 = 2;
let t210 = self.active_width[2];
self.cur_active_width[t209] = t210;
let t211 = 3;
let t212 = self.active_width[3];
self.cur_active_width[t211] = t212;
let t213 = 4;
let t214 = self.active_width[4];
self.cur_active_width[t213] = t214;
let t215 = 5;
let t216 = self.active_width[5];
self.cur_active_width[t215] = t216;
let t217 = 6;
let t218 = self.active_width[6];
self.cur_active_width[t217] = t218;
let t219 = 7;
let t220 = self.active_width[7];
self.cur_active_width[t219] = t220;
let t221 = (self.size.mem_top - 7) as usize;
let t222 = self.mem[r as usize].rh();
self.mem[t221].set_rh(t222);
self.free_node(r, DELTA_NODE_SIZE);
}
} else {
if self.mem[prev_r as usize].b0() == DELTA_NODE {
r = self.mem[prev_r as usize].rh();
if r == (self.size.mem_top - 7) {
let t223 = 0;
let t224 = self.cur_active_width[0] - self.mem[(prev_r + 1) as usize].int();
self.cur_active_width[t223] = t224;
let t225 = 1;
let t226 = self.cur_active_width[1] - self.mem[(prev_r + 2) as usize].int();
self.cur_active_width[t225] = t226;
let t227 = 2;
let t228 = self.cur_active_width[2] - self.mem[(prev_r + 3) as usize].int();
self.cur_active_width[t227] = t228;
let t229 = 3;
let t230 = self.cur_active_width[3] - self.mem[(prev_r + 4) as usize].int();
self.cur_active_width[t229] = t230;
let t231 = 4;
let t232 = self.cur_active_width[4] - self.mem[(prev_r + 5) as usize].int();
self.cur_active_width[t231] = t232;
let t233 = 5;
let t234 = self.cur_active_width[5] - self.mem[(prev_r + 6) as usize].int();
self.cur_active_width[t233] = t234;
let t235 = 6;
let t236 = self.cur_active_width[6] - self.mem[(prev_r + 7) as usize].int();
self.cur_active_width[t235] = t236;
let t237 = 7;
let t238 = self.cur_active_width[7] - self.mem[(prev_r + 8) as usize].int();
self.cur_active_width[t237] = t238;
self.mem[prev_prev_r as usize].set_rh(self.size.mem_top - 7);
self.free_node(prev_r, DELTA_NODE_SIZE);
prev_r = prev_prev_r;
} else {
if self.mem[r as usize].b0() == DELTA_NODE {
let t240 = 0;
let t241 = self.cur_active_width[0] + self.mem[(r + 1) as usize].int();
self.cur_active_width[t240] = t241;
let t242 = 1;
let t243 = self.cur_active_width[1] + self.mem[(r + 2) as usize].int();
self.cur_active_width[t242] = t243;
let t244 = 2;
let t245 = self.cur_active_width[2] + self.mem[(r + 3) as usize].int();
self.cur_active_width[t244] = t245;
let t246 = 3;
let t247 = self.cur_active_width[3] + self.mem[(r + 4) as usize].int();
self.cur_active_width[t246] = t247;
let t248 = 4;
let t249 = self.cur_active_width[4] + self.mem[(r + 5) as usize].int();
self.cur_active_width[t248] = t249;
let t250 = 5;
let t251 = self.cur_active_width[5] + self.mem[(r + 6) as usize].int();
self.cur_active_width[t250] = t251;
let t252 = 6;
let t253 = self.cur_active_width[6] + self.mem[(r + 7) as usize].int();
self.cur_active_width[t252] = t253;
let t254 = 7;
let t255 = self.cur_active_width[7] + self.mem[(r + 8) as usize].int();
self.cur_active_width[t254] = t255;
let t256 = (prev_r + 1) as usize;
let t257 = self.mem[(prev_r + 1) as usize].int() + self.mem[(r + 1) as usize].int();
self.mem[t256].set_int(t257);
let t258 = (prev_r + 2) as usize;
let t259 = self.mem[(prev_r + 2) as usize].int() + self.mem[(r + 2) as usize].int();
self.mem[t258].set_int(t259);
let t260 = (prev_r + 3) as usize;
let t261 = self.mem[(prev_r + 3) as usize].int() + self.mem[(r + 3) as usize].int();
self.mem[t260].set_int(t261);
let t262 = (prev_r + 4) as usize;
let t263 = self.mem[(prev_r + 4) as usize].int() + self.mem[(r + 4) as usize].int();
self.mem[t262].set_int(t263);
let t264 = (prev_r + 5) as usize;
let t265 = self.mem[(prev_r + 5) as usize].int() + self.mem[(r + 5) as usize].int();
self.mem[t264].set_int(t265);
let t266 = (prev_r + 6) as usize;
let t267 = self.mem[(prev_r + 6) as usize].int() + self.mem[(r + 6) as usize].int();
self.mem[t266].set_int(t267);
let t268 = (prev_r + 7) as usize;
let t269 = self.mem[(prev_r + 7) as usize].int() + self.mem[(r + 7) as usize].int();
self.mem[t268].set_int(t269);
let t270 = (prev_r + 8) as usize;
let t271 = self.mem[(prev_r + 8) as usize].int() + self.mem[(r + 8) as usize].int();
self.mem[t270].set_int(t271);
let t272 = prev_r as usize;
let t273 = self.mem[r as usize].rh();
self.mem[t272].set_rh(t273);
self.free_node(r, DELTA_NODE_SIZE);
}
}
}
}
break; }
}
}
if self.cur_p == self.printed_node {
if self.cur_p != 0 {
if self.mem[self.cur_p as usize].b0() == DISC_NODE {
t = self.mem[self.cur_p as usize].b1();
while t > 0 {
t = t - 1;
self.printed_node = self.mem[self.printed_node as usize].rh();
}
}
}
}
}

pub fn post_line_break(&mut self, mut d: bool) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut disc_break: bool = Default::default();
let mut post_disc_break: bool = Default::default();
let mut cur_width: i32 = Default::default();
let mut cur_indent: i32 = Default::default();
let mut t: i32 = Default::default();
let mut pen: i32 = Default::default();
let mut cur_line: i32 = Default::default();
let mut lr_ptr: i32 = Default::default();
lr_ptr = self.cur_list.etex_aux_field;
q = self.mem[(self.best_bet + 1) as usize].rh();
self.cur_p = 0;
loop {
r = q;
q = self.mem[(q + 1) as usize].lh();
let t1 = (r + 1) as usize;
let t2 = self.cur_p;
self.mem[t1].set_lh(t2);
self.cur_p = r;
if q == 0 { break; } }
cur_line = self.cur_list.pg_field + 1;
loop {
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
q = self.mem[(self.size.mem_top - 3) as usize].rh();
if lr_ptr != 0 {
self.temp_ptr = lr_ptr;
r = q;
loop {
s = self.new_math(0, (self.mem[self.temp_ptr as usize].lh() - AFTER) + BEFORE);
self.mem[s as usize].set_rh(r);
r = s;
self.temp_ptr = self.mem[self.temp_ptr as usize].rh();
if self.temp_ptr == 0 { break; } }
self.mem[(self.size.mem_top - 3) as usize].set_rh(r);
}
while q != self.mem[(self.cur_p + 1) as usize].rh() {
if !(q >= self.hi_mem_min) {
if self.mem[q as usize].b0() == MATH_NODE {
if (self.mem[q as usize].b1() & 1 != 0) {
if lr_ptr != 0 {
if self.mem[lr_ptr as usize].lh() == ((L_CODE * (self.mem[q as usize].b1() / L_CODE)) + END_M_CODE) {
self.temp_ptr = lr_ptr;
lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t6 = self.temp_ptr as usize;
let t7 = self.avail;
self.mem[t6].set_rh(t7);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
}
}
} else {
self.temp_ptr = self.get_avail();
let t8 = self.temp_ptr as usize;
let t9 = (L_CODE * (self.mem[q as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t8].set_lh(t9);
let t10 = self.temp_ptr as usize;
self.mem[t10].set_rh(lr_ptr);
lr_ptr = self.temp_ptr;
}
}
}
q = self.mem[q as usize].rh();
}
}
q = self.mem[(self.cur_p + 1) as usize].rh();
disc_break = false;
post_disc_break = false;
'done_on3: {
if q != 0 {
if self.mem[q as usize].b0() == GLUE_NODE {
if self.ltx_on {
q = self.ltx_right_margin(q, false);
}
self.delete_glue_ref(self.mem[(q + 1) as usize].lh());
let t11 = (q + 1) as usize;
let t12 = self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh();
self.mem[t11].set_lh(t12);
self.mem[q as usize].set_b1(RIGHT_SKIP_CODE + 1);
let t14 = self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh() as usize;
let t15 = self.mem[self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh() as usize].rh() + 1;
self.mem[t14].set_rh(t15);
break 'done_on3;
} else {
if self.mem[q as usize].b0() == DISC_NODE {
t = self.mem[q as usize].b1();
if t == 0 {
r = self.mem[q as usize].rh();
} else {
r = q;
while t > 1 {
r = self.mem[r as usize].rh();
t = t - 1;
}
s = self.mem[r as usize].rh();
r = self.mem[s as usize].rh();
self.mem[s as usize].set_rh(0);
self.flush_node_list(self.mem[q as usize].rh());
self.mem[q as usize].set_b1(0);
}
if self.mem[(q + 1) as usize].rh() != 0 {
s = self.mem[(q + 1) as usize].rh();
while self.mem[s as usize].rh() != 0 {
s = self.mem[s as usize].rh();
}
self.mem[s as usize].set_rh(r);
r = self.mem[(q + 1) as usize].rh();
self.mem[(q + 1) as usize].set_rh(0);
post_disc_break = true;
}
if self.mem[(q + 1) as usize].lh() != 0 {
s = self.mem[(q + 1) as usize].lh();
self.mem[q as usize].set_rh(s);
while self.mem[s as usize].rh() != 0 {
s = self.mem[s as usize].rh();
}
self.mem[(q + 1) as usize].set_lh(0);
q = s;
}
self.mem[q as usize].set_rh(r);
disc_break = true;
} else {
if self.mem[q as usize].b0() == KERN_NODE {
self.mem[(q + WIDTH_OFFSET) as usize].set_int(0);
} else {
if self.mem[q as usize].b0() == MATH_NODE {
self.mem[(q + WIDTH_OFFSET) as usize].set_int(0);
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
if (self.mem[q as usize].b1() & 1 != 0) {
if lr_ptr != 0 {
if self.mem[lr_ptr as usize].lh() == ((L_CODE * (self.mem[q as usize].b1() / L_CODE)) + END_M_CODE) {
self.temp_ptr = lr_ptr;
lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t25 = self.temp_ptr as usize;
let t26 = self.avail;
self.mem[t25].set_rh(t26);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
}
}
} else {
self.temp_ptr = self.get_avail();
let t27 = self.temp_ptr as usize;
let t28 = (L_CODE * (self.mem[q as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t27].set_lh(t28);
let t29 = self.temp_ptr as usize;
self.mem[t29].set_rh(lr_ptr);
lr_ptr = self.temp_ptr;
}
}
}
}
}
}
} else {
q = self.size.mem_top - 3;
while self.mem[q as usize].rh() != 0 {
q = self.mem[q as usize].rh();
}
}
if self.ltx_on {
q = self.ltx_right_margin(q, disc_break);
}
r = self.new_param_glue(RIGHT_SKIP_CODE);
let t30 = r as usize;
let t31 = self.mem[q as usize].rh();
self.mem[t30].set_rh(t31);
self.mem[q as usize].set_rh(r);
q = r;
}
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
if lr_ptr != 0 {
s = self.size.mem_top - 3;
r = self.mem[s as usize].rh();
while r != q {
s = r;
r = self.mem[s as usize].rh();
}
r = lr_ptr;
while r != 0 {
self.temp_ptr = self.new_math(0, self.mem[r as usize].lh());
let t33 = s as usize;
let t34 = self.temp_ptr;
self.mem[t33].set_rh(t34);
s = self.temp_ptr;
r = self.mem[r as usize].rh();
}
self.mem[s as usize].set_rh(q);
}
}
r = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(0);
q = self.mem[(self.size.mem_top - 3) as usize].rh();
self.mem[(self.size.mem_top - 3) as usize].set_rh(r);
if self.ltx_on {
q = self.ltx_left_margin(q);
}
if self.eqtb[(GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize].rh() != self.size.mem_bot {
r = self.new_param_glue(LEFT_SKIP_CODE);
self.mem[r as usize].set_rh(q);
q = r;
}
if cur_line > self.last_special_line {
cur_width = self.second_width;
cur_indent = self.second_indent;
} else {
if self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() == 0 {
cur_width = self.first_width;
cur_indent = self.first_indent;
} else {
cur_width = self.mem[(self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * cur_line)) as usize].int();
cur_indent = self.mem[((self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * cur_line)) - 1) as usize].int();
}
}
if self.spreading {
self.ltx_expand(q, cur_width);
}
self.adjust_tail = self.size.mem_top - 5;
self.just_box = self.hpack(q, cur_width, EXACTLY);
let t39 = (self.just_box + 4) as usize;
self.mem[t39].set_int(cur_indent);
self.append_to_vlist(self.just_box);
if (self.size.mem_top - 5) != self.adjust_tail {
let t40 = self.cur_list.tail_field as usize;
let t41 = self.mem[(self.size.mem_top - 5) as usize].rh();
self.mem[t40].set_rh(t41);
self.cur_list.tail_field = self.adjust_tail;
}
self.adjust_tail = 0;
if (cur_line + 1) != self.best_line {
q = self.eqtb[(INTER_LINE_PENALTIES_LOC - ACTIVE_BASE) as usize].rh();
if q != 0 {
r = cur_line;
if r > self.mem[(q + 1) as usize].int() {
r = self.mem[(q + 1) as usize].int();
}
pen = self.mem[((q + r) + 1) as usize].int();
} else {
pen = self.eqtb[(INT_BASE + INTER_LINE_PENALTY_CODE - ACTIVE_BASE) as usize].int();
}
q = self.eqtb[(CLUB_PENALTIES_LOC - ACTIVE_BASE) as usize].rh();
if q != 0 {
r = cur_line - self.cur_list.pg_field;
if r > self.mem[(q + 1) as usize].int() {
r = self.mem[(q + 1) as usize].int();
}
pen = pen + self.mem[((q + r) + 1) as usize].int();
} else {
if cur_line == (self.cur_list.pg_field + 1) {
pen = pen + self.eqtb[(INT_BASE + CLUB_PENALTY_CODE - ACTIVE_BASE) as usize].int();
}
}
if d {
q = self.eqtb[(DISPLAY_WIDOW_PENALTIES_LOC - ACTIVE_BASE) as usize].rh();
} else {
q = self.eqtb[(WIDOW_PENALTIES_LOC - ACTIVE_BASE) as usize].rh();
}
if q != 0 {
r = (self.best_line - cur_line) - 1;
if r > self.mem[(q + 1) as usize].int() {
r = self.mem[(q + 1) as usize].int();
}
pen = pen + self.mem[((q + r) + 1) as usize].int();
} else {
if (cur_line + 2) == self.best_line {
if d {
pen = pen + self.eqtb[(INT_BASE + DISPLAY_WIDOW_PENALTY_CODE - ACTIVE_BASE) as usize].int();
} else {
pen = pen + self.eqtb[(INT_BASE + WIDOW_PENALTY_CODE - ACTIVE_BASE) as usize].int();
}
}
}
if disc_break {
pen = pen + self.eqtb[(INT_BASE + BROKEN_PENALTY_CODE - ACTIVE_BASE) as usize].int();
}
if pen != 0 {
r = self.new_penalty(pen);
let t42 = self.cur_list.tail_field as usize;
self.mem[t42].set_rh(r);
self.cur_list.tail_field = r;
}
}
cur_line = cur_line + 1;
self.cur_p = self.mem[(self.cur_p + 1) as usize].lh();
if self.cur_p != 0 {
if !post_disc_break {
r = self.size.mem_top - 3;
'done1_on43: {
loop {
q = self.mem[r as usize].rh();
if q == self.mem[(self.cur_p + 1) as usize].rh() {
break 'done1_on43;
}
if q >= self.hi_mem_min {
break 'done1_on43;
}
if self.mem[q as usize].b0() < MATH_NODE {
break 'done1_on43;
}
if self.mem[q as usize].b0() == KERN_NODE {
if self.mem[q as usize].b1() != EXPLICIT {
break 'done1_on43;
}
}
r = q;
if self.mem[q as usize].b0() == MATH_NODE {
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
if (self.mem[q as usize].b1() & 1 != 0) {
if lr_ptr != 0 {
if self.mem[lr_ptr as usize].lh() == ((L_CODE * (self.mem[q as usize].b1() / L_CODE)) + END_M_CODE) {
self.temp_ptr = lr_ptr;
lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t44 = self.temp_ptr as usize;
let t45 = self.avail;
self.mem[t44].set_rh(t45);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
}
}
} else {
self.temp_ptr = self.get_avail();
let t46 = self.temp_ptr as usize;
let t47 = (L_CODE * (self.mem[q as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t46].set_lh(t47);
let t48 = self.temp_ptr as usize;
self.mem[t48].set_rh(lr_ptr);
lr_ptr = self.temp_ptr;
}
}
}
}
}
if r != (self.size.mem_top - 3) {
self.mem[r as usize].set_rh(0);
self.flush_node_list(self.mem[(self.size.mem_top - 3) as usize].rh());
self.mem[(self.size.mem_top - 3) as usize].set_rh(q);
}
}
}
if self.cur_p == 0 { break; } }
if (cur_line != self.best_line) || (self.mem[(self.size.mem_top - 3) as usize].rh() != 0) {
self.confusion(951);
}
self.cur_list.pg_field = self.best_line - 1;
self.cur_list.etex_aux_field = lr_ptr;
}

pub fn reconstitute(&mut self, mut j: i32, mut n: i32, mut bchar: i32, mut hchar: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut t: i32 = Default::default();
let mut q: Word = Default::default();
let mut cur_rh: i32 = Default::default();
let mut test_char: i32 = Default::default();
let mut w: i32 = Default::default();
let mut k: i32 = Default::default();
self.hyphen_passed = 0;
t = self.size.mem_top - 4;
w = 0;
self.mem[(self.size.mem_top - 4) as usize].set_rh(0);
self.cur_l = self.hu[j as usize] + MIN_QUARTERWORD;
self.cur_q = t;
if j == 0 {
self.ligature_present = self.init_lig;
p = self.init_list;
if self.ligature_present {
self.lft_hit = self.init_lft;
}
while p > 0 {
let t3 = self.get_avail();
let t4 = t as usize;
self.mem[t4].set_rh(t3);
t = self.mem[t as usize].rh();
let t5 = t as usize;
let t6 = self.hf;
self.mem[t5].set_b0(t6);
let t7 = t as usize;
let t8 = self.mem[p as usize].b1();
self.mem[t7].set_b1(t8);
p = self.mem[p as usize].rh();
}
} else {
if self.cur_l < (256 + MIN_QUARTERWORD) {
let t9 = self.get_avail();
let t10 = t as usize;
self.mem[t10].set_rh(t9);
t = self.mem[t as usize].rh();
let t11 = t as usize;
let t12 = self.hf;
self.mem[t11].set_b0(t12);
let t13 = t as usize;
let t14 = self.cur_l;
self.mem[t13].set_b1(t14);
}
}
self.lig_stack = 0;
if j < n {
self.cur_r = self.hu[(j + 1) as usize] + MIN_QUARTERWORD;
} else {
self.cur_r = bchar;
}
if (self.hyf[j as usize] & 1 != 0) {
cur_rh = hchar;
} else {
cur_rh = 256 + MIN_QUARTERWORD;
}
'continue_again1: loop {
'done_on1: {
if self.cur_l == (256 + MIN_QUARTERWORD) {
k = self.bchar_label[(self.hf - FONT_BASE) as usize];
if k == NON_ADDRESS {
break 'done_on1;
} else {
q = self.font_info[k as usize];
}
} else {
q = self.font_info[(self.char_base[(self.hf - FONT_BASE) as usize] + self.cur_l) as usize];
if ((q.b2() - MIN_QUARTERWORD) % 4) != LIG_TAG {
break 'done_on1;
}
k = self.lig_kern_base[(self.hf - FONT_BASE) as usize] + q.b3();
q = self.font_info[k as usize];
if q.b0() > (128 + MIN_QUARTERWORD) {
k = (((self.lig_kern_base[(self.hf - FONT_BASE) as usize] + (256 * q.b2())) + q.b3()) + 32768) - (256 * (128 + MIN_QUARTERWORD));
q = self.font_info[k as usize];
}
}
if cur_rh < (256 + MIN_QUARTERWORD) {
test_char = cur_rh;
} else {
test_char = self.cur_r;
}
loop {
if q.b1() == test_char {
if q.b0() <= (128 + MIN_QUARTERWORD) {
if cur_rh < (256 + MIN_QUARTERWORD) {
self.hyphen_passed = j;
hchar = 256 + MIN_QUARTERWORD;
cur_rh = 256 + MIN_QUARTERWORD;
continue 'continue_again1;
} else {
if hchar < (256 + MIN_QUARTERWORD) {
if (self.hyf[j as usize] & 1 != 0) {
self.hyphen_passed = j;
hchar = 256 + MIN_QUARTERWORD;
}
}
if q.b2() < (128 + MIN_QUARTERWORD) {
if self.cur_l == (256 + MIN_QUARTERWORD) {
self.lft_hit = true;
}
if j == n {
if self.lig_stack == 0 {
self.rt_hit = true;
}
}
if self.interrupt != 0 {
self.pause_for_instructions();
}
match q.b2() {
1 | 5 => { // 1+min_quarterword, 5+min_quarterword
self.cur_l = q.b3();
self.ligature_present = true;
}
2 | 6 => { // 2+min_quarterword, 6+min_quarterword
self.cur_r = q.b3();
if self.lig_stack > 0 {
let t15 = self.lig_stack as usize;
let t16 = self.cur_r;
self.mem[t15].set_b1(t16);
} else {
self.lig_stack = self.new_lig_item(self.cur_r);
if j == n {
bchar = 256 + MIN_QUARTERWORD;
} else {
p = self.get_avail();
let t17 = (self.lig_stack + 1) as usize;
self.mem[t17].set_rh(p);
let t18 = p as usize;
let t19 = self.hu[(j + 1) as usize] + MIN_QUARTERWORD;
self.mem[t18].set_b1(t19);
let t20 = p as usize;
let t21 = self.hf;
self.mem[t20].set_b0(t21);
}
}
}
3 => { // 3+min_quarterword
self.cur_r = q.b3();
p = self.lig_stack;
self.lig_stack = self.new_lig_item(self.cur_r);
let t22 = self.lig_stack as usize;
self.mem[t22].set_rh(p);
}
7 | 11 => { // 7+min_quarterword, 11+min_quarterword
if self.ligature_present {
p = self.new_ligature(self.hf, self.cur_l, self.mem[self.cur_q as usize].rh());
if self.lft_hit {
self.mem[p as usize].set_b1(2);
self.lft_hit = false;
}
if false {
if self.lig_stack == 0 {
let t24 = p as usize;
let t25 = self.mem[p as usize].b1() + 1;
self.mem[t24].set_b1(t25);
self.rt_hit = false;
}
}
let t26 = self.cur_q as usize;
self.mem[t26].set_rh(p);
t = p;
self.ligature_present = false;
}
self.cur_q = t;
self.cur_l = q.b3();
self.ligature_present = true;
}
_ => {
self.cur_l = q.b3();
self.ligature_present = true;
if self.lig_stack > 0 {
if self.mem[(self.lig_stack + 1) as usize].rh() > 0 {
let t27 = t as usize;
let t28 = self.mem[(self.lig_stack + 1) as usize].rh();
self.mem[t27].set_rh(t28);
t = self.mem[t as usize].rh();
j = j + 1;
}
p = self.lig_stack;
self.lig_stack = self.mem[p as usize].rh();
self.free_node(p, SMALL_NODE_SIZE);
if self.lig_stack == 0 {
if j < n {
self.cur_r = self.hu[(j + 1) as usize] + MIN_QUARTERWORD;
} else {
self.cur_r = bchar;
}
if (self.hyf[j as usize] & 1 != 0) {
cur_rh = hchar;
} else {
cur_rh = 256 + MIN_QUARTERWORD;
}
} else {
self.cur_r = self.mem[self.lig_stack as usize].b1();
}
} else {
if j == n {
break 'done_on1;
} else {
let t29 = self.get_avail();
let t30 = t as usize;
self.mem[t30].set_rh(t29);
t = self.mem[t as usize].rh();
let t31 = t as usize;
let t32 = self.hf;
self.mem[t31].set_b0(t32);
let t33 = t as usize;
let t34 = self.cur_r;
self.mem[t33].set_b1(t34);
j = j + 1;
if j < n {
self.cur_r = self.hu[(j + 1) as usize] + MIN_QUARTERWORD;
} else {
self.cur_r = bchar;
}
if (self.hyf[j as usize] & 1 != 0) {
cur_rh = hchar;
} else {
cur_rh = 256 + MIN_QUARTERWORD;
}
}
}
}
}
if q.b2() > (4 + MIN_QUARTERWORD) {
if q.b2() != (7 + MIN_QUARTERWORD) {
break 'done_on1;
}
}
continue 'continue_again1;
}
w = self.font_info[((self.kern_base[(self.hf - FONT_BASE) as usize] + (256 * q.b2())) + q.b3()) as usize].int();
break 'done_on1;
}
}
}
if q.b0() >= (128 + MIN_QUARTERWORD) {
if cur_rh == (256 + MIN_QUARTERWORD) {
break 'done_on1;
} else {
cur_rh = 256 + MIN_QUARTERWORD;
continue 'continue_again1;
}
}
k = ((k + q.b0()) - MIN_QUARTERWORD) + 1;
q = self.font_info[k as usize];
}
}
if self.ligature_present {
p = self.new_ligature(self.hf, self.cur_l, self.mem[self.cur_q as usize].rh());
if self.lft_hit {
self.mem[p as usize].set_b1(2);
self.lft_hit = false;
}
if self.rt_hit {
if self.lig_stack == 0 {
let t36 = p as usize;
let t37 = self.mem[p as usize].b1() + 1;
self.mem[t36].set_b1(t37);
self.rt_hit = false;
}
}
let t38 = self.cur_q as usize;
self.mem[t38].set_rh(p);
t = p;
self.ligature_present = false;
}
if w != 0 {
let t39 = self.new_kern(w);
let t40 = t as usize;
self.mem[t40].set_rh(t39);
t = self.mem[t as usize].rh();
w = 0;
}
if self.lig_stack > 0 {
self.cur_q = t;
self.cur_l = self.mem[self.lig_stack as usize].b1();
self.ligature_present = true;
if self.mem[(self.lig_stack + 1) as usize].rh() > 0 {
let t41 = t as usize;
let t42 = self.mem[(self.lig_stack + 1) as usize].rh();
self.mem[t41].set_rh(t42);
t = self.mem[t as usize].rh();
j = j + 1;
}
p = self.lig_stack;
self.lig_stack = self.mem[p as usize].rh();
self.free_node(p, SMALL_NODE_SIZE);
if self.lig_stack == 0 {
if j < n {
self.cur_r = self.hu[(j + 1) as usize] + MIN_QUARTERWORD;
} else {
self.cur_r = bchar;
}
if (self.hyf[j as usize] & 1 != 0) {
cur_rh = hchar;
} else {
cur_rh = 256 + MIN_QUARTERWORD;
}
} else {
self.cur_r = self.mem[self.lig_stack as usize].b1();
}
continue 'continue_again1;
}
break; }
result = j;
result }

pub fn hyphenate(&mut self) {
let mut i: i32 = Default::default();
let mut j: i32 = Default::default();
let mut l: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut bchar: i32 = Default::default();
let mut major_tail: i32 = Default::default();
let mut minor_tail: i32 = Default::default();
let mut c: i32 = Default::default();
let mut c_loc: i32 = Default::default();
let mut r_count: i32 = Default::default();
let mut hyf_node: i32 = Default::default();
let mut z: i32 = Default::default();
let mut v: i32 = Default::default();
let mut h: i32 = Default::default();
let mut k: i32 = Default::default();
let mut u: i32 = Default::default();
for t2 in 0..=self.hn { j = t2;
self.hyf[j as usize] = 0;
}
h = self.hc[1];
self.hn = self.hn + 1;
let t4 = self.hn as usize;
let t5 = self.cur_lang;
self.hc[t4] = t5;
for t6 in 2..=self.hn { j = t6;
h = ((h + h) + self.hc[j as usize]) % HYPH_SIZE;
}
'exit_on1: {
'found_on1: {
'not_found_on1: {
loop {
k = self.hyph_word[h as usize];
if k == 0 {
break 'not_found_on1;
}
if (self.str_start[(k + 1) as usize] - self.str_start[k as usize]) < self.hn {
break 'not_found_on1;
}
'done_on7: {
if (self.str_start[(k + 1) as usize] - self.str_start[k as usize]) == self.hn {
j = 1;
u = self.str_start[k as usize];
loop {
if i32::from(self.str_pool[u as usize]) < self.hc[j as usize] {
break 'not_found_on1;
}
if i32::from(self.str_pool[u as usize]) > self.hc[j as usize] {
break 'done_on7;
}
j = j + 1;
u = u + 1;
if j > self.hn { break; } }
s = self.hyph_list[h as usize];
while s != 0 {
let t8 = self.mem[s as usize].lh() as usize;
self.hyf[t8] = 1;
s = self.mem[s as usize].rh();
}
self.hn = self.hn - 1;
break 'found_on1;
}
}
if h > 0 {
h = h - 1;
} else {
h = HYPH_SIZE;
}
}
}
self.hn = self.hn - 1;
if self.trie[(self.cur_lang + 1) as usize].b1() != (self.cur_lang + MIN_QUARTERWORD) {
break 'exit_on1;
}
self.hc[0] = 0;
let t10 = (self.hn + 1) as usize;
self.hc[t10] = 0;
let t11 = (self.hn + 2) as usize;
self.hc[t11] = 256;
for t12 in 0..=(self.hn - self.r_hyf) + 1 { j = t12;
z = self.trie[(self.cur_lang + 1) as usize].rh() + self.hc[j as usize];
l = j;
while self.hc[l as usize] == (self.trie[z as usize].b1() - MIN_QUARTERWORD) {
if self.trie[z as usize].b0() != MIN_QUARTERWORD {
v = self.trie[z as usize].b0();
loop {
v = v + self.op_start[self.cur_lang as usize];
i = l - self.hyf_distance[(v - 1) as usize];
if self.hyf_num[(v - 1) as usize] > self.hyf[i as usize] {
let t13 = i as usize;
let t14 = self.hyf_num[(v - 1) as usize];
self.hyf[t13] = t14;
}
v = self.hyf_next[(v - 1) as usize];
if v == MIN_QUARTERWORD { break; } }
}
l = l + 1;
z = self.trie[z as usize].rh() + self.hc[l as usize];
}
}
}
for t15 in 0..=self.l_hyf - 1 { j = t15;
self.hyf[j as usize] = 0;
}
for t17 in 0..=self.r_hyf - 1 { j = t17;
let t18 = (self.hn - j) as usize;
self.hyf[t18] = 0;
}
'found1_on1: {
for t19 in self.l_hyf..=self.hn - self.r_hyf { j = t19;
if (self.hyf[j as usize] & 1 != 0) {
break 'found1_on1;
}
}
break 'exit_on1;
}
q = self.mem[self.hb as usize].rh();
let t20 = self.hb as usize;
self.mem[t20].set_rh(0);
r = self.mem[self.ha as usize].rh();
let t21 = self.ha as usize;
self.mem[t21].set_rh(0);
bchar = self.hyf_bchar;
'common_ending_on1: {
'found2_on1: {
if self.ha >= self.hi_mem_min {
if self.mem[self.ha as usize].b0() != self.hf {
break 'found2_on1;
} else {
self.init_list = self.ha;
self.init_lig = false;
let t22 = 0;
let t23 = self.mem[self.ha as usize].b1() - MIN_QUARTERWORD;
self.hu[t22] = t23;
}
} else {
if self.mem[self.ha as usize].b0() == LIGATURE_NODE {
if self.mem[(self.ha + 1) as usize].b0() != self.hf {
break 'found2_on1;
} else {
self.init_list = self.mem[(self.ha + 1) as usize].rh();
self.init_lig = true;
self.init_lft = self.mem[self.ha as usize].b1() > 1;
let t24 = 0;
let t25 = self.mem[(self.ha + 1) as usize].b1() - MIN_QUARTERWORD;
self.hu[t24] = t25;
if self.init_list == 0 {
if self.init_lft {
self.hu[0] = 256;
self.init_lig = false;
}
}
self.free_node(self.ha, SMALL_NODE_SIZE);
}
} else {
if !(r >= self.hi_mem_min) {
if self.mem[r as usize].b0() == LIGATURE_NODE {
if self.mem[r as usize].b1() > 1 {
break 'found2_on1;
}
}
}
j = 1;
s = self.ha;
self.init_list = 0;
break 'common_ending_on1;
}
}
s = self.cur_p;
while self.mem[s as usize].rh() != self.ha {
s = self.mem[s as usize].rh();
}
j = 0;
break 'common_ending_on1;
}
s = self.ha;
j = 0;
self.hu[0] = 256;
self.init_lig = false;
self.init_list = 0;
}
self.flush_node_list(r);
loop {
l = j;
j = self.reconstitute(j, self.hn, bchar, self.hyf_char + MIN_QUARTERWORD) + 1;
if self.hyphen_passed == 0 {
let t28 = s as usize;
let t29 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t28].set_rh(t29);
while self.mem[s as usize].rh() > 0 {
s = self.mem[s as usize].rh();
}
if (self.hyf[(j - 1) as usize] & 1 != 0) {
l = j;
self.hyphen_passed = j - 1;
self.mem[(self.size.mem_top - 4) as usize].set_rh(0);
}
}
if self.hyphen_passed > 0 {
loop {
r = self.get_node(SMALL_NODE_SIZE);
let t31 = r as usize;
let t32 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t31].set_rh(t32);
self.mem[r as usize].set_b0(DISC_NODE);
major_tail = r;
r_count = 0;
while self.mem[major_tail as usize].rh() > 0 {
major_tail = self.mem[major_tail as usize].rh();
r_count = r_count + 1;
}
i = self.hyphen_passed;
self.hyf[i as usize] = 0;
minor_tail = 0;
self.mem[(r + 1) as usize].set_lh(0);
hyf_node = self.new_character(self.hf, self.hyf_char);
if hyf_node != 0 {
i = i + 1;
c = self.hu[i as usize];
let t36 = i as usize;
let t37 = self.hyf_char;
self.hu[t36] = t37;
let t38 = hyf_node as usize;
let t39 = self.avail;
self.mem[t38].set_rh(t39);
self.avail = hyf_node;
self.dyn_used = self.dyn_used - 1;
}
while l <= i {
l = self.reconstitute(l, i, self.font_bchar[(self.hf - FONT_BASE) as usize], 256 + MIN_QUARTERWORD) + 1;
if self.mem[(self.size.mem_top - 4) as usize].rh() > 0 {
if minor_tail == 0 {
let t40 = (r + 1) as usize;
let t41 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t40].set_lh(t41);
} else {
let t42 = minor_tail as usize;
let t43 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t42].set_rh(t43);
}
minor_tail = self.mem[(self.size.mem_top - 4) as usize].rh();
while self.mem[minor_tail as usize].rh() > 0 {
minor_tail = self.mem[minor_tail as usize].rh();
}
}
}
if hyf_node != 0 {
let t44 = i as usize;
self.hu[t44] = c;
l = i;
i = i - 1;
}
minor_tail = 0;
self.mem[(r + 1) as usize].set_rh(0);
c_loc = 0;
if self.bchar_label[(self.hf - FONT_BASE) as usize] != NON_ADDRESS {
l = l - 1;
c = self.hu[l as usize];
c_loc = l;
self.hu[l as usize] = 256;
}
while l < j {
loop {
l = self.reconstitute(l, self.hn, bchar, 256 + MIN_QUARTERWORD) + 1;
if c_loc > 0 {
let t47 = c_loc as usize;
self.hu[t47] = c;
c_loc = 0;
}
if self.mem[(self.size.mem_top - 4) as usize].rh() > 0 {
if minor_tail == 0 {
let t48 = (r + 1) as usize;
let t49 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t48].set_rh(t49);
} else {
let t50 = minor_tail as usize;
let t51 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t50].set_rh(t51);
}
minor_tail = self.mem[(self.size.mem_top - 4) as usize].rh();
while self.mem[minor_tail as usize].rh() > 0 {
minor_tail = self.mem[minor_tail as usize].rh();
}
}
if l >= j { break; } }
while l > j {
j = self.reconstitute(j, self.hn, bchar, 256 + MIN_QUARTERWORD) + 1;
let t52 = major_tail as usize;
let t53 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t52].set_rh(t53);
while self.mem[major_tail as usize].rh() > 0 {
major_tail = self.mem[major_tail as usize].rh();
r_count = r_count + 1;
}
}
}
if r_count > 127 {
let t54 = s as usize;
let t55 = self.mem[r as usize].rh();
self.mem[t54].set_rh(t55);
self.mem[r as usize].set_rh(0);
self.flush_node_list(r);
} else {
self.mem[s as usize].set_rh(r);
self.mem[r as usize].set_b1(r_count);
}
s = major_tail;
self.hyphen_passed = j - 1;
self.mem[(self.size.mem_top - 4) as usize].set_rh(0);
if !(self.hyf[(j - 1) as usize] & 1 != 0) { break; } }
}
if j > self.hn { break; } }
self.mem[s as usize].set_rh(q);
self.flush_list(self.init_list);
}
}

pub fn new_trie_op(&mut self, mut d: i32, mut n: i32, mut v: i32) -> i32 {
let mut result: i32 = Default::default();
let mut h: i32 = Default::default();
let mut u: i32 = Default::default();
let mut l: i32 = Default::default();
h = ((((n + (313 * d)) + (361 * v)) + (1009 * self.cur_lang)).abs() % (self.size.trie_op_size + self.size.trie_op_size)) - self.size.trie_op_size;
'exit_on1: {
loop {
l = self.trie_op_hash[(h - (-self.size.trie_op_size)) as usize];
if l == 0 {
if self.trie_op_ptr == self.size.trie_op_size {
self.overflow(961, self.size.trie_op_size);
}
u = self.trie_used[self.cur_lang as usize];
if u == MAX_QUARTERWORD {
self.overflow(962, MAX_QUARTERWORD - MIN_QUARTERWORD);
}
self.trie_op_ptr = self.trie_op_ptr + 1;
u = u + 1;
let t2 = self.cur_lang as usize;
self.trie_used[t2] = u;
let t3 = (self.trie_op_ptr - 1) as usize;
self.hyf_distance[t3] = d;
let t4 = (self.trie_op_ptr - 1) as usize;
self.hyf_num[t4] = n;
let t5 = (self.trie_op_ptr - 1) as usize;
self.hyf_next[t5] = v;
let t6 = (self.trie_op_ptr - 1) as usize;
let t7 = (self.cur_lang) as u8;
self.trie_op_lang[t6] = t7;
let t8 = (h - (-self.size.trie_op_size)) as usize;
let t9 = self.trie_op_ptr;
self.trie_op_hash[t8] = t9;
let t10 = (self.trie_op_ptr - 1) as usize;
self.trie_op_val[t10] = u;
result = u;
break 'exit_on1;
}
if (((self.hyf_distance[(l - 1) as usize] == d) && (self.hyf_num[(l - 1) as usize] == n)) && (self.hyf_next[(l - 1) as usize] == v)) && (i32::from(self.trie_op_lang[(l - 1) as usize]) == self.cur_lang) {
result = self.trie_op_val[(l - 1) as usize];
break 'exit_on1;
}
if h > (-self.size.trie_op_size) {
h = h - 1;
} else {
h = self.size.trie_op_size;
}
}
}
result }

pub fn trie_node(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut h: i32 = Default::default();
let mut q: i32 = Default::default();
h = (((i32::from(self.trie_c[p as usize]) + (1009 * self.trie_o[p as usize])) + (2718 * self.trie_l[p as usize])) + (3142 * self.trie_r[p as usize])).abs() % self.size.trie_size;
'exit_on1: {
loop {
q = self.trie_hash[h as usize];
if q == 0 {
self.trie_hash[h as usize] = p;
result = p;
break 'exit_on1;
}
if (((self.trie_c[q as usize] == self.trie_c[p as usize]) && (self.trie_o[q as usize] == self.trie_o[p as usize])) && (self.trie_l[q as usize] == self.trie_l[p as usize])) && (self.trie_r[q as usize] == self.trie_r[p as usize]) {
result = q;
break 'exit_on1;
}
if h > 0 {
h = h - 1;
} else {
h = self.size.trie_size;
}
}
}
result }

pub fn compress_trie(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
if p == 0 {
result = 0;
} else {
let t1 = self.compress_trie(self.trie_l[p as usize]);
let t2 = p as usize;
self.trie_l[t2] = t1;
let t3 = self.compress_trie(self.trie_r[p as usize]);
let t4 = p as usize;
self.trie_r[t4] = t3;
result = self.trie_node(p);
}
result }

pub fn first_fit(&mut self, mut p: i32) {
let mut h: i32 = Default::default();
let mut z: i32 = Default::default();
let mut q: i32 = Default::default();
let mut c: i32 = Default::default();
let mut l: i32 = Default::default();
let mut r: i32 = Default::default();
let mut ll: i32 = Default::default();
c = i32::from(self.trie_c[p as usize]);
z = self.trie_min[c as usize];
'found_on1: {
loop {
h = z - c;
if self.trie_max < (h + 256) {
if self.size.trie_size <= (h + 256) {
self.overflow(963, self.size.trie_size);
}
loop {
self.trie_max = self.trie_max + 1;
let t3 = (self.trie_max - 1) as usize;
self.trie_taken[t3] = false;
let t4 = self.trie_max as usize;
let t5 = self.trie_max + 1;
self.trie[t4].set_rh(t5);
let t6 = self.trie_max as usize;
let t7 = self.trie_max - 1;
self.trie[t6].set_lh(t7);
if self.trie_max == (h + 256) { break; } }
}
'not_found_on2: {
if self.trie_taken[(h - 1) as usize] {
break 'not_found_on2;
}
q = self.trie_r[p as usize];
while q > 0 {
if self.trie[(h + i32::from(self.trie_c[q as usize])) as usize].rh() == 0 {
break 'not_found_on2;
}
q = self.trie_r[q as usize];
}
break 'found_on1;
}
z = self.trie[z as usize].rh();
}
}
self.trie_taken[(h - 1) as usize] = true;
self.trie_hash[p as usize] = h;
q = p;
loop {
z = h + i32::from(self.trie_c[q as usize]);
l = self.trie[z as usize].lh();
r = self.trie[z as usize].rh();
self.trie[r as usize].set_lh(l);
self.trie[l as usize].set_rh(r);
self.trie[z as usize].set_rh(0);
if l < 256 {
if z < 256 {
ll = z;
} else {
ll = 256;
}
loop {
self.trie_min[l as usize] = r;
l = l + 1;
if l == ll { break; } }
}
q = self.trie_r[q as usize];
if q == 0 { break; } }
}

pub fn trie_pack(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
loop {
q = self.trie_l[p as usize];
if (q > 0) && (self.trie_hash[q as usize] == 0) {
self.first_fit(q);
self.trie_pack(q);
}
p = self.trie_r[p as usize];
if p == 0 { break; } }
}

pub fn trie_fix(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut c: i32 = Default::default();
let mut z: i32 = Default::default();
z = self.trie_hash[p as usize];
loop {
q = self.trie_l[p as usize];
c = i32::from(self.trie_c[p as usize]);
let t1 = (z + c) as usize;
let t2 = self.trie_hash[q as usize];
self.trie[t1].set_rh(t2);
let t3 = (z + c) as usize;
let t4 = c + MIN_QUARTERWORD;
self.trie[t3].set_b1(t4);
let t5 = (z + c) as usize;
let t6 = self.trie_o[p as usize];
self.trie[t5].set_b0(t6);
if q > 0 {
self.trie_fix(q);
}
p = self.trie_r[p as usize];
if p == 0 { break; } }
}

pub fn new_patterns(&mut self) {
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
let mut digit_sensed: bool = Default::default();
let mut v: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut first_child: bool = Default::default();
let mut c: i32 = Default::default();
if self.trie_not_ready {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.cur_lang = 0;
} else {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() > 255 {
self.cur_lang = 0;
} else {
self.cur_lang = self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int();
}
}
self.scan_left_brace();
k = 0;
self.hyf[0] = 0;
digit_sensed = false;
'done_on1: {
loop {
self.get_x_token();
match self.cur_cmd {
11 | 12 => { // letter, other_char
if (digit_sensed || (self.cur_chr < 48)) || (self.cur_chr > 57) {
if self.cur_chr == 46 {
self.cur_chr = 0;
} else {
self.cur_chr = self.eqtb[(LC_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
if self.cur_chr == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(969);
self.help_ptr = 1;
self.help_line[0] = 968;
self.error();
}
}
if k < 63 {
k = k + 1;
let t4 = k as usize;
let t5 = self.cur_chr;
self.hc[t4] = t5;
self.hyf[k as usize] = 0;
digit_sensed = false;
}
} else {
if k < 63 {
let t7 = k as usize;
let t8 = self.cur_chr - 48;
self.hyf[t7] = t8;
digit_sensed = true;
}
}
}
10 | 2 => { // spacer, right_brace
if k > 0 {
if self.hc[1] == 0 {
self.hyf[0] = 0;
}
if self.hc[k as usize] == 0 {
self.hyf[k as usize] = 0;
}
l = k;
v = MIN_QUARTERWORD;
'done1_on9: {
loop {
if self.hyf[l as usize] != 0 {
v = self.new_trie_op(k - l, self.hyf[l as usize], v);
}
if l > 0 {
l = l - 1;
} else {
break 'done1_on9;
}
}
}
q = 0;
let t12 = 0;
let t13 = self.cur_lang;
self.hc[t12] = t13;
while l <= k {
c = self.hc[l as usize];
l = l + 1;
p = self.trie_l[q as usize];
first_child = true;
while (p > 0) && (c > i32::from(self.trie_c[p as usize])) {
q = p;
p = self.trie_r[q as usize];
first_child = false;
}
if (p == 0) || (c < i32::from(self.trie_c[p as usize])) {
if self.trie_ptr == self.size.trie_size {
self.overflow(963, self.size.trie_size);
}
self.trie_ptr = self.trie_ptr + 1;
let t14 = self.trie_ptr as usize;
self.trie_r[t14] = p;
p = self.trie_ptr;
self.trie_l[p as usize] = 0;
if first_child {
self.trie_l[q as usize] = p;
} else {
self.trie_r[q as usize] = p;
}
let t18 = p as usize;
let t19 = (c) as u8;
self.trie_c[t18] = t19;
self.trie_o[p as usize] = MIN_QUARTERWORD;
}
q = p;
}
if self.trie_o[q as usize] != MIN_QUARTERWORD {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(970);
self.help_ptr = 1;
self.help_line[0] = 968;
self.error();
}
self.trie_o[q as usize] = v;
}
if self.cur_cmd == RIGHT_BRACE {
break 'done_on1;
}
k = 0;
self.hyf[0] = 0;
digit_sensed = false;
}
_ => {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(967);
self.print_esc(965);
self.help_ptr = 1;
self.help_line[0] = 968;
self.error();
}
}
}
}
if self.eqtb[(INT_BASE + SAVING_HYPH_CODES_CODE - ACTIVE_BASE) as usize].int() > 0 {
c = self.cur_lang;
first_child = false;
p = 0;
loop {
q = p;
p = self.trie_r[q as usize];
if (p == 0) || (c <= i32::from(self.trie_c[p as usize])) { break; } }
if (p == 0) || (c < i32::from(self.trie_c[p as usize])) {
if self.trie_ptr == self.size.trie_size {
self.overflow(963, self.size.trie_size);
}
self.trie_ptr = self.trie_ptr + 1;
let t25 = self.trie_ptr as usize;
self.trie_r[t25] = p;
p = self.trie_ptr;
self.trie_l[p as usize] = 0;
if first_child {
self.trie_l[q as usize] = p;
} else {
self.trie_r[q as usize] = p;
}
let t29 = p as usize;
let t30 = (c) as u8;
self.trie_c[t29] = t30;
self.trie_o[p as usize] = MIN_QUARTERWORD;
}
q = p;
p = self.trie_l[q as usize];
first_child = true;
for t32 in 0..=255 { c = t32;
if (self.eqtb[(LC_CODE_BASE + c - ACTIVE_BASE) as usize].rh() > 0) || ((c == 255) && first_child) {
if p == 0 {
if self.trie_ptr == self.size.trie_size {
self.overflow(963, self.size.trie_size);
}
self.trie_ptr = self.trie_ptr + 1;
let t33 = self.trie_ptr as usize;
self.trie_r[t33] = p;
p = self.trie_ptr;
self.trie_l[p as usize] = 0;
if first_child {
self.trie_l[q as usize] = p;
} else {
self.trie_r[q as usize] = p;
}
let t37 = p as usize;
let t38 = (c) as u8;
self.trie_c[t37] = t38;
self.trie_o[p as usize] = MIN_QUARTERWORD;
} else {
let t40 = p as usize;
let t41 = (c) as u8;
self.trie_c[t40] = t41;
}
let t42 = p as usize;
let t43 = self.eqtb[(LC_CODE_BASE + c - ACTIVE_BASE) as usize].rh() + MIN_QUARTERWORD;
self.trie_o[t42] = t43;
q = p;
p = self.trie_r[q as usize];
first_child = false;
}
}
if first_child {
self.trie_l[q as usize] = 0;
} else {
self.trie_r[q as usize] = 0;
}
}
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(964);
self.print_esc(965);
self.help_ptr = 1;
self.help_line[0] = 966;
self.error();
let t47 = self.scan_toks(false, false);
let t48 = (self.size.mem_top - 12) as usize;
self.mem[t48].set_rh(t47);
self.flush_list(self.def_ref);
}
}

pub fn init_trie(&mut self) {
let mut p: i32 = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut t: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut h: Word = Default::default();
self.op_start[0] = -MIN_QUARTERWORD;
for t2 in 1..=255 { j = t2;
let t3 = j as usize;
let t4 = (self.op_start[(j - 1) as usize] + self.trie_used[(j - 1) as usize]) - MIN_QUARTERWORD;
self.op_start[t3] = t4;
}
for t5 in 1..=self.trie_op_ptr { j = t5;
let t6 = (j - (-self.size.trie_op_size)) as usize;
let t7 = self.op_start[usize::from(self.trie_op_lang[(j - 1) as usize])] + self.trie_op_val[(j - 1) as usize];
self.trie_op_hash[t6] = t7;
}
for t8 in 1..=self.trie_op_ptr { j = t8;
while self.trie_op_hash[(j - (-self.size.trie_op_size)) as usize] > j {
k = self.trie_op_hash[(j - (-self.size.trie_op_size)) as usize];
t = self.hyf_distance[(k - 1) as usize];
let t9 = (k - 1) as usize;
let t10 = self.hyf_distance[(j - 1) as usize];
self.hyf_distance[t9] = t10;
self.hyf_distance[(j - 1) as usize] = t;
t = self.hyf_num[(k - 1) as usize];
let t12 = (k - 1) as usize;
let t13 = self.hyf_num[(j - 1) as usize];
self.hyf_num[t12] = t13;
self.hyf_num[(j - 1) as usize] = t;
t = self.hyf_next[(k - 1) as usize];
let t15 = (k - 1) as usize;
let t16 = self.hyf_next[(j - 1) as usize];
self.hyf_next[t15] = t16;
self.hyf_next[(j - 1) as usize] = t;
let t18 = (j - (-self.size.trie_op_size)) as usize;
let t19 = self.trie_op_hash[(k - (-self.size.trie_op_size)) as usize];
self.trie_op_hash[t18] = t19;
self.trie_op_hash[(k - (-self.size.trie_op_size)) as usize] = k;
}
}
for t21 in 0..=self.size.trie_size { p = t21;
self.trie_hash[p as usize] = 0;
}
let t23 = self.compress_trie(self.trie_r[0]);
let t24 = 0;
self.trie_r[t24] = t23;
let t25 = self.compress_trie(self.trie_l[0]);
let t26 = 0;
self.trie_l[t26] = t25;
for t27 in 0..=self.trie_ptr { p = t27;
self.trie_hash[p as usize] = 0;
}
for t29 in 0..=255 { p = t29;
self.trie_min[p as usize] = p + 1;
}
self.trie[0].set_rh(1);
self.trie_max = 0;
if self.trie_l[0] != 0 {
self.first_fit(self.trie_l[0]);
self.trie_pack(self.trie_l[0]);
}
if self.trie_r[0] != 0 {
if self.trie_l[0] == 0 {
for t32 in 0..=255 { p = t32;
self.trie_min[p as usize] = p + 2;
}
}
self.first_fit(self.trie_r[0]);
self.trie_pack(self.trie_r[0]);
self.hyph_start = self.trie_hash[self.trie_r[0] as usize];
}
h.set_rh(0);
h.set_b0(MIN_QUARTERWORD);
h.set_b1(MIN_QUARTERWORD);
if self.trie_max == 0 {
for t34 in 0..=256 { r = t34;
self.trie[r as usize] = h;
}
self.trie_max = 256;
} else {
if self.trie_r[0] > 0 {
self.trie_fix(self.trie_r[0]);
}
if self.trie_l[0] > 0 {
self.trie_fix(self.trie_l[0]);
}
r = 0;
loop {
s = self.trie[r as usize].rh();
self.trie[r as usize] = h;
r = s;
if r > self.trie_max { break; } }
}
self.trie[0].set_b1(63 + MIN_QUARTERWORD);
self.trie_not_ready = false;
}

pub fn line_break(&mut self, mut d: bool) {
let mut auto_breaking: bool = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut prev_s: i32 = Default::default();
let mut f: i32 = Default::default();
let mut j: i32 = Default::default();
let mut c: i32 = Default::default();
self.pack_begin_line = self.cur_list.ml_field;
let t2 = (self.size.mem_top - 3) as usize;
let t3 = self.mem[self.cur_list.head_field as usize].rh();
self.mem[t2].set_rh(t3);
if self.cur_list.tail_field >= self.hi_mem_min {
let t4 = self.new_penalty(INF_PENALTY);
let t5 = self.cur_list.tail_field as usize;
self.mem[t5].set_rh(t4);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
} else {
if self.mem[self.cur_list.tail_field as usize].b0() != GLUE_NODE {
let t6 = self.new_penalty(INF_PENALTY);
let t7 = self.cur_list.tail_field as usize;
self.mem[t7].set_rh(t6);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
} else {
let t8 = self.cur_list.tail_field as usize;
self.mem[t8].set_b0(PENALTY_NODE);
self.delete_glue_ref(self.mem[(self.cur_list.tail_field + 1) as usize].lh());
self.flush_node_list(self.mem[(self.cur_list.tail_field + 1) as usize].rh());
let t9 = (self.cur_list.tail_field + 1) as usize;
self.mem[t9].set_int(INF_PENALTY);
}
}
let t10 = self.new_param_glue(PAR_FILL_SKIP_CODE);
let t11 = self.cur_list.tail_field as usize;
self.mem[t11].set_rh(t10);
self.last_line_fill = self.mem[self.cur_list.tail_field as usize].rh();
self.init_cur_lang = self.cur_list.pg_field % 65536;
self.init_l_hyf = self.cur_list.pg_field / 4194304;
self.init_r_hyf = (self.cur_list.pg_field / 65536) % 64;
self.pop_nest();
self.no_shrink_error_yet = true;
if (self.mem[self.eqtb[(GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize].rh() as usize].b1() != NORMAL) && (self.mem[(self.eqtb[(GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize].rh() + 3) as usize].int() != 0) {
let t12 = self.finite_shrink(self.eqtb[(GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize].rh());
let t13 = (GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize;
self.eqtb[t13].set_rh(t12);
}
if (self.mem[self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh() as usize].b1() != NORMAL) && (self.mem[(self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh() + 3) as usize].int() != 0) {
let t14 = self.finite_shrink(self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh());
let t15 = (GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize;
self.eqtb[t15].set_rh(t14);
}
q = self.eqtb[(GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize].rh();
r = self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh();
let t16 = 0;
let t17 = self.mem[(q + WIDTH_OFFSET) as usize].int() + self.mem[(r + WIDTH_OFFSET) as usize].int();
self.background[t16] = t17;
self.background[1] = 0;
self.background[2] = 0;
self.background[3] = 0;
self.background[4] = 0;
let t22 = (2 + self.mem[q as usize].b0() - 1) as usize;
let t23 = self.mem[(q + 2) as usize].int();
self.background[t22] = t23;
let t24 = (2 + self.mem[r as usize].b0() - 1) as usize;
let t25 = self.background[(2 + self.mem[r as usize].b0() - 1) as usize] + self.mem[(r + 2) as usize].int();
self.background[t24] = t25;
let t26 = 5;
let t27 = self.mem[(q + 3) as usize].int() + self.mem[(r + 3) as usize].int();
self.background[t26] = t27;
self.do_last_line_fit = false;
self.active_node_size = ACTIVE_NODE_SIZE_NORMAL;
if self.eqtb[(INT_BASE + LAST_LINE_FIT_CODE - ACTIVE_BASE) as usize].int() > 0 {
q = self.mem[(self.last_line_fill + 1) as usize].lh();
if (self.mem[(q + 2) as usize].int() > 0) && (self.mem[q as usize].b0() > NORMAL) {
if ((self.background[2] == 0) && (self.background[3] == 0)) && (self.background[4] == 0) {
self.do_last_line_fit = true;
self.active_node_size = ACTIVE_NODE_SIZE_EXTENDED;
self.fill_width[0] = 0;
self.fill_width[1] = 0;
self.fill_width[2] = 0;
let t31 = (self.mem[q as usize].b0() - 1) as usize;
let t32 = self.mem[(q + 2) as usize].int();
self.fill_width[t31] = t32;
}
}
}
self.minimum_demerits = 1073741823;
self.minimal_demerits[(TIGHT_FIT - VERY_LOOSE_FIT) as usize] = 1073741823;
self.minimal_demerits[(DECENT_FIT - VERY_LOOSE_FIT) as usize] = 1073741823;
self.minimal_demerits[(LOOSE_FIT - VERY_LOOSE_FIT) as usize] = 1073741823;
self.minimal_demerits[(VERY_LOOSE_FIT - VERY_LOOSE_FIT) as usize] = 1073741823;
if self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() == 0 {
if self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int() == 0 {
self.last_special_line = 0;
self.second_width = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int();
self.second_indent = 0;
} else {
self.last_special_line = self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].int().abs();
if self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].int() < 0 {
self.first_width = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int() - self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int().abs();
if self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int() >= 0 {
self.first_indent = self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int();
} else {
self.first_indent = 0;
}
self.second_width = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int();
self.second_indent = 0;
} else {
self.first_width = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int();
self.first_indent = 0;
self.second_width = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int() - self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int().abs();
if self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int() >= 0 {
self.second_indent = self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int();
} else {
self.second_indent = 0;
}
}
}
} else {
self.last_special_line = self.mem[self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() as usize].lh() - 1;
self.second_width = self.mem[(self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * (self.last_special_line + 1))) as usize].int();
self.second_indent = self.mem[((self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * self.last_special_line)) + 1) as usize].int();
}
if self.eqtb[(INT_BASE + LOOSENESS_CODE - ACTIVE_BASE) as usize].int() == 0 {
self.easy_line = self.last_special_line;
} else {
self.easy_line = 268435455;
}
self.spreading = false;
self.protruding = false;
if self.ltx_on {
self.ltx_begin_lines();
}
self.threshold = self.eqtb[(INT_BASE + PRETOLERANCE_CODE - ACTIVE_BASE) as usize].int();
if self.threshold >= 0 {
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
self.print_nl(945);
}
self.second_pass = false;
self.final_pass = false;
} else {
self.threshold = self.eqtb[(INT_BASE + TOLERANCE_CODE - ACTIVE_BASE) as usize].int();
self.second_pass = true;
self.final_pass = self.eqtb[(DIMEN_BASE + EMERGENCY_STRETCH_CODE - ACTIVE_BASE) as usize].int() <= 0;
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
}
}
'done_on1: {
loop {
if self.threshold > INF_BAD {
self.threshold = INF_BAD;
}
if self.second_pass {
if self.trie_not_ready {
self.init_trie();
}
self.cur_lang = self.init_cur_lang;
self.l_hyf = self.init_l_hyf;
self.r_hyf = self.init_r_hyf;
if self.trie[(self.hyph_start + self.cur_lang) as usize].b1() != (self.cur_lang + MIN_QUARTERWORD) {
self.hyph_index = 0;
} else {
self.hyph_index = self.trie[(self.hyph_start + self.cur_lang) as usize].rh();
}
}
q = self.get_node(self.active_node_size);
self.mem[q as usize].set_b0(UNHYPHENATED);
self.mem[q as usize].set_b1(DECENT_FIT);
self.mem[q as usize].set_rh(self.size.mem_top - 7);
self.mem[(q + 1) as usize].set_rh(0);
let t41 = (q + 1) as usize;
let t42 = self.cur_list.pg_field + 1;
self.mem[t41].set_lh(t42);
self.mem[(q + 2) as usize].set_int(0);
self.mem[(self.size.mem_top - 7) as usize].set_rh(q);
if self.do_last_line_fit {
self.mem[(q + 3) as usize].set_int(0);
self.mem[(q + 4) as usize].set_int(0);
}
let t47 = 0;
let t48 = self.background[0];
self.active_width[t47] = t48;
let t49 = 1;
let t50 = self.background[1];
self.active_width[t49] = t50;
let t51 = 2;
let t52 = self.background[2];
self.active_width[t51] = t52;
let t53 = 3;
let t54 = self.background[3];
self.active_width[t53] = t54;
let t55 = 4;
let t56 = self.background[4];
self.active_width[t55] = t56;
let t57 = 5;
let t58 = self.background[5];
self.active_width[t57] = t58;
let t59 = 6;
let t60 = self.background[6];
self.active_width[t59] = t60;
let t61 = 7;
let t62 = self.background[7];
self.active_width[t61] = t62;
if self.ltx_on {
self.ltx_begin_pass();
}
self.passive = 0;
self.printed_node = self.size.mem_top - 3;
self.pass_number = 0;
self.font_in_short_display = FONT_BASE;
self.cur_p = self.mem[(self.size.mem_top - 3) as usize].rh();
auto_breaking = true;
self.prev_p = self.cur_p;
while (self.cur_p != 0) && (self.mem[(self.size.mem_top - 7) as usize].rh() != (self.size.mem_top - 7)) {
if self.cur_p >= self.hi_mem_min {
loop {
self.prev_p = self.cur_p;
f = self.mem[self.cur_p as usize].b0();
let t64 = 0;
let t65 = self.active_width[0] + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[self.cur_p as usize].b1()) as usize].b0()) as usize].int();
self.active_width[t64] = t65;
if self.spreading {
self.ltx_spread(0, self.cur_p);
}
self.cur_p = self.mem[self.cur_p as usize].rh();
if !(self.cur_p >= self.hi_mem_min) { break; } }
}
'done5_on63: {
match self.mem[self.cur_p as usize].b0() {
0 | 1 | 2 => { // hlist_node, vlist_node, rule_node
let t66 = 0;
let t67 = self.active_width[0] + self.mem[(self.cur_p + WIDTH_OFFSET) as usize].int();
self.active_width[t66] = t67;
}
8 => { // whatsit_node
if self.mem[self.cur_p as usize].b1() == LANGUAGE_NODE {
self.cur_lang = self.mem[(self.cur_p + 1) as usize].rh();
self.l_hyf = self.mem[(self.cur_p + 1) as usize].b0();
self.r_hyf = self.mem[(self.cur_p + 1) as usize].b1();
if self.trie[(self.hyph_start + self.cur_lang) as usize].b1() != (self.cur_lang + MIN_QUARTERWORD) {
self.hyph_index = 0;
} else {
self.hyph_index = self.trie[(self.hyph_start + self.cur_lang) as usize].rh();
}
}
if (self.mem[self.cur_p as usize].b1() >= LTX_BASE) && (self.mem[self.cur_p as usize].b1() < (LTX_BASE + 2)) {
let t68 = 0;
let t69 = self.active_width[0] + self.mem[(self.cur_p + WIDTH_OFFSET) as usize].int();
self.active_width[t68] = t69;
}
}
10 => { // glue_node
if auto_breaking {
if self.prev_p >= self.hi_mem_min {
self.try_break(0, UNHYPHENATED);
} else {
if self.mem[self.prev_p as usize].b0() < MATH_NODE {
self.try_break(0, UNHYPHENATED);
} else {
if (self.mem[self.prev_p as usize].b0() == KERN_NODE) && (self.mem[self.prev_p as usize].b1() != EXPLICIT) {
self.try_break(0, UNHYPHENATED);
}
}
}
}
if (self.mem[self.mem[(self.cur_p + 1) as usize].lh() as usize].b1() != NORMAL) && (self.mem[(self.mem[(self.cur_p + 1) as usize].lh() + 3) as usize].int() != 0) {
let t70 = self.finite_shrink(self.mem[(self.cur_p + 1) as usize].lh());
let t71 = (self.cur_p + 1) as usize;
self.mem[t71].set_lh(t70);
}
q = self.mem[(self.cur_p + 1) as usize].lh();
let t72 = 0;
let t73 = self.active_width[0] + self.mem[(q + WIDTH_OFFSET) as usize].int();
self.active_width[t72] = t73;
let t74 = (2 + self.mem[q as usize].b0() - 1) as usize;
let t75 = self.active_width[(2 + self.mem[q as usize].b0() - 1) as usize] + self.mem[(q + 2) as usize].int();
self.active_width[t74] = t75;
let t76 = 5;
let t77 = self.active_width[5] + self.mem[(q + 3) as usize].int();
self.active_width[t76] = t77;
if self.second_pass && auto_breaking {
prev_s = self.cur_p;
s = self.mem[prev_s as usize].rh();
'done1_on78: {
if s != 0 {
'done2_on79: {
loop {
'continue_on80: {
if s >= self.hi_mem_min {
c = self.mem[s as usize].b1() - MIN_QUARTERWORD;
self.hf = self.mem[s as usize].b0();
} else {
if self.mem[s as usize].b0() == LIGATURE_NODE {
if self.mem[(s + 1) as usize].rh() == 0 {
break 'continue_on80;
} else {
q = self.mem[(s + 1) as usize].rh();
c = self.mem[q as usize].b1() - MIN_QUARTERWORD;
self.hf = self.mem[q as usize].b0();
}
} else {
if (self.mem[s as usize].b0() == KERN_NODE) && (self.mem[s as usize].b1() == NORMAL) {
break 'continue_on80;
} else {
if (self.mem[s as usize].b0() == MATH_NODE) && (self.mem[s as usize].b1() >= L_CODE) {
break 'continue_on80;
} else {
if self.mem[s as usize].b0() == WHATSIT_NODE {
if self.mem[s as usize].b1() == LANGUAGE_NODE {
self.cur_lang = self.mem[(s + 1) as usize].rh();
self.l_hyf = self.mem[(s + 1) as usize].b0();
self.r_hyf = self.mem[(s + 1) as usize].b1();
if self.trie[(self.hyph_start + self.cur_lang) as usize].b1() != (self.cur_lang + MIN_QUARTERWORD) {
self.hyph_index = 0;
} else {
self.hyph_index = self.trie[(self.hyph_start + self.cur_lang) as usize].rh();
}
}
break 'continue_on80;
} else {
break 'done1_on78;
}
}
}
}
}
if self.hyph_index == 0 {
let t81 = 0;
let t82 = self.eqtb[(LC_CODE_BASE + c - ACTIVE_BASE) as usize].rh();
self.hc[t81] = t82;
} else {
if self.trie[(self.hyph_index + c) as usize].b1() != (c + MIN_QUARTERWORD) {
self.hc[0] = 0;
} else {
let t84 = 0;
let t85 = self.trie[(self.hyph_index + c) as usize].b0() - MIN_QUARTERWORD;
self.hc[t84] = t85;
}
}
if self.hc[0] != 0 {
if (self.hc[0] == c) || (self.eqtb[(INT_BASE + UC_HYPH_CODE - ACTIVE_BASE) as usize].int() > 0) {
break 'done2_on79;
} else {
break 'done1_on78;
}
}
}
prev_s = s;
s = self.mem[prev_s as usize].rh();
}
}
self.hyf_char = self.hyphen_char[(self.hf - FONT_BASE) as usize];
if self.hyf_char < 0 {
break 'done1_on78;
}
if self.hyf_char > 255 {
break 'done1_on78;
}
self.ha = prev_s;
if (self.l_hyf + self.r_hyf) > 63 {
break 'done1_on78;
}
self.hn = 0;
'done3_on79: {
loop {
if s >= self.hi_mem_min {
if self.mem[s as usize].b0() != self.hf {
break 'done3_on79;
}
self.hyf_bchar = self.mem[s as usize].b1();
c = self.hyf_bchar - MIN_QUARTERWORD;
if self.hyph_index == 0 {
let t86 = 0;
let t87 = self.eqtb[(LC_CODE_BASE + c - ACTIVE_BASE) as usize].rh();
self.hc[t86] = t87;
} else {
if self.trie[(self.hyph_index + c) as usize].b1() != (c + MIN_QUARTERWORD) {
self.hc[0] = 0;
} else {
let t89 = 0;
let t90 = self.trie[(self.hyph_index + c) as usize].b0() - MIN_QUARTERWORD;
self.hc[t89] = t90;
}
}
if self.hc[0] == 0 {
break 'done3_on79;
}
if self.hn == 63 {
break 'done3_on79;
}
self.hb = s;
self.hn = self.hn + 1;
let t91 = self.hn as usize;
self.hu[t91] = c;
let t92 = self.hn as usize;
let t93 = self.hc[0];
self.hc[t92] = t93;
self.hyf_bchar = 256 + MIN_QUARTERWORD;
} else {
if self.mem[s as usize].b0() == LIGATURE_NODE {
if self.mem[(s + 1) as usize].b0() != self.hf {
break 'done3_on79;
}
j = self.hn;
q = self.mem[(s + 1) as usize].rh();
if q > 0 {
self.hyf_bchar = self.mem[q as usize].b1();
}
while q > 0 {
c = self.mem[q as usize].b1() - MIN_QUARTERWORD;
if self.hyph_index == 0 {
let t94 = 0;
let t95 = self.eqtb[(LC_CODE_BASE + c - ACTIVE_BASE) as usize].rh();
self.hc[t94] = t95;
} else {
if self.trie[(self.hyph_index + c) as usize].b1() != (c + MIN_QUARTERWORD) {
self.hc[0] = 0;
} else {
let t97 = 0;
let t98 = self.trie[(self.hyph_index + c) as usize].b0() - MIN_QUARTERWORD;
self.hc[t97] = t98;
}
}
if self.hc[0] == 0 {
break 'done3_on79;
}
if j == 63 {
break 'done3_on79;
}
j = j + 1;
let t99 = j as usize;
self.hu[t99] = c;
let t100 = j as usize;
let t101 = self.hc[0];
self.hc[t100] = t101;
q = self.mem[q as usize].rh();
}
self.hb = s;
self.hn = j;
if (self.mem[s as usize].b1() & 1 != 0) {
self.hyf_bchar = self.font_bchar[(self.hf - FONT_BASE) as usize];
} else {
self.hyf_bchar = 256 + MIN_QUARTERWORD;
}
} else {
if (self.mem[s as usize].b0() == KERN_NODE) && (self.mem[s as usize].b1() == NORMAL) {
self.hb = s;
self.hyf_bchar = self.font_bchar[(self.hf - FONT_BASE) as usize];
} else {
break 'done3_on79;
}
}
}
s = self.mem[s as usize].rh();
}
}
if self.hn < (self.l_hyf + self.r_hyf) {
break 'done1_on78;
}
'done4_on79: {
loop {
if !(s >= self.hi_mem_min) {
match self.mem[s as usize].b0() {
6 => { // ligature_node
}
11 => { // kern_node
if self.mem[s as usize].b1() != NORMAL {
break 'done4_on79;
}
}
8 | 10 | 12 | 3 | 5 | 4 => { // whatsit_node, glue_node, penalty_node, ins_node, adjust_node, mark_node
break 'done4_on79;
}
9 => { // math_node
if self.mem[s as usize].b1() >= L_CODE {
break 'done4_on79;
} else {
break 'done1_on78;
}
}
_ => {
break 'done1_on78;
}
}
}
s = self.mem[s as usize].rh();
}
}
self.hyphenate();
}
}
}
}
11 => { // kern_node
if self.mem[self.cur_p as usize].b1() == EXPLICIT {
if (!(self.mem[self.cur_p as usize].rh() >= self.hi_mem_min)) && auto_breaking {
if self.mem[self.mem[self.cur_p as usize].rh() as usize].b0() == GLUE_NODE {
self.try_break(0, UNHYPHENATED);
}
}
let t102 = 0;
let t103 = self.active_width[0] + self.mem[(self.cur_p + WIDTH_OFFSET) as usize].int();
self.active_width[t102] = t103;
} else {
let t104 = 0;
let t105 = self.active_width[0] + self.mem[(self.cur_p + WIDTH_OFFSET) as usize].int();
self.active_width[t104] = t105;
if self.spreading {
self.ltx_spread(0, self.cur_p);
}
}
}
6 => { // ligature_node
f = self.mem[(self.cur_p + 1) as usize].b0();
let t106 = 0;
let t107 = self.active_width[0] + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[(self.cur_p + 1) as usize].b1()) as usize].b0()) as usize].int();
self.active_width[t106] = t107;
if self.spreading {
self.ltx_spread(0, self.cur_p);
}
}
7 => { // disc_node
s = self.mem[(self.cur_p + 1) as usize].lh();
self.disc_width = 0;
self.disc_stretch = 0;
self.disc_shrink = 0;
if s == 0 {
self.try_break(self.eqtb[(INT_BASE + EX_HYPHEN_PENALTY_CODE - ACTIVE_BASE) as usize].int(), HYPHENATED);
} else {
loop {
if s >= self.hi_mem_min {
f = self.mem[s as usize].b0();
self.disc_width = self.disc_width + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[s as usize].b1()) as usize].b0()) as usize].int();
} else {
match self.mem[s as usize].b0() {
6 => { // ligature_node
f = self.mem[(s + 1) as usize].b0();
self.disc_width = self.disc_width + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[(s + 1) as usize].b1()) as usize].b0()) as usize].int();
}
0 | 1 | 2 | 11 => { // hlist_node, vlist_node, rule_node, kern_node
self.disc_width = self.disc_width + self.mem[(s + WIDTH_OFFSET) as usize].int();
}
_ => {
self.confusion(949);
}
}
}
if self.spreading {
self.ltx_spread(2, s);
}
s = self.mem[s as usize].rh();
if s == 0 { break; } }
let t108 = 0;
let t109 = self.active_width[0] + self.disc_width;
self.active_width[t108] = t109;
let t110 = 6;
let t111 = self.active_width[6] + self.disc_stretch;
self.active_width[t110] = t111;
let t112 = 7;
let t113 = self.active_width[7] + self.disc_shrink;
self.active_width[t112] = t113;
self.try_break(self.eqtb[(INT_BASE + HYPHEN_PENALTY_CODE - ACTIVE_BASE) as usize].int(), HYPHENATED);
let t114 = 0;
let t115 = self.active_width[0] - self.disc_width;
self.active_width[t114] = t115;
let t116 = 6;
let t117 = self.active_width[6] - self.disc_stretch;
self.active_width[t116] = t117;
let t118 = 7;
let t119 = self.active_width[7] - self.disc_shrink;
self.active_width[t118] = t119;
}
r = self.mem[self.cur_p as usize].b1();
s = self.mem[self.cur_p as usize].rh();
while r > 0 {
if s >= self.hi_mem_min {
f = self.mem[s as usize].b0();
let t120 = 0;
let t121 = self.active_width[0] + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[s as usize].b1()) as usize].b0()) as usize].int();
self.active_width[t120] = t121;
} else {
match self.mem[s as usize].b0() {
6 => { // ligature_node
f = self.mem[(s + 1) as usize].b0();
let t122 = 0;
let t123 = self.active_width[0] + self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[(s + 1) as usize].b1()) as usize].b0()) as usize].int();
self.active_width[t122] = t123;
}
0 | 1 | 2 | 11 => { // hlist_node, vlist_node, rule_node, kern_node
let t124 = 0;
let t125 = self.active_width[0] + self.mem[(s + WIDTH_OFFSET) as usize].int();
self.active_width[t124] = t125;
}
_ => {
self.confusion(950);
}
}
}
if self.spreading {
self.ltx_spread(0, s);
}
r = r - 1;
s = self.mem[s as usize].rh();
}
self.prev_p = self.cur_p;
self.cur_p = s;
break 'done5_on63;
}
9 => { // math_node
if self.mem[self.cur_p as usize].b1() < L_CODE {
auto_breaking = (self.mem[self.cur_p as usize].b1() & 1 != 0);
}
if (!(self.mem[self.cur_p as usize].rh() >= self.hi_mem_min)) && auto_breaking {
if self.mem[self.mem[self.cur_p as usize].rh() as usize].b0() == GLUE_NODE {
self.try_break(0, UNHYPHENATED);
}
}
let t126 = 0;
let t127 = self.active_width[0] + self.mem[(self.cur_p + WIDTH_OFFSET) as usize].int();
self.active_width[t126] = t127;
}
12 => { // penalty_node
self.try_break(self.mem[(self.cur_p + 1) as usize].int(), UNHYPHENATED);
}
4 | 3 | 5 => { // mark_node, ins_node, adjust_node
}
_ => {
self.confusion(948);
}
}
self.prev_p = self.cur_p;
self.cur_p = self.mem[self.cur_p as usize].rh();
}
}
if self.cur_p == 0 {
self.try_break(EJECT_PENALTY, HYPHENATED);
if self.mem[(self.size.mem_top - 7) as usize].rh() != (self.size.mem_top - 7) {
r = self.mem[(self.size.mem_top - 7) as usize].rh();
self.fewest_demerits = 1073741823;
loop {
if self.mem[r as usize].b0() != DELTA_NODE {
if self.mem[(r + 2) as usize].int() < self.fewest_demerits {
self.fewest_demerits = self.mem[(r + 2) as usize].int();
self.best_bet = r;
}
}
r = self.mem[r as usize].rh();
if r == (self.size.mem_top - 7) { break; } }
self.best_line = self.mem[(self.best_bet + 1) as usize].lh();
if self.eqtb[(INT_BASE + LOOSENESS_CODE - ACTIVE_BASE) as usize].int() == 0 {
break 'done_on1;
}
r = self.mem[(self.size.mem_top - 7) as usize].rh();
self.actual_looseness = 0;
loop {
if self.mem[r as usize].b0() != DELTA_NODE {
self.line_diff = self.mem[(r + 1) as usize].lh() - self.best_line;
if ((self.line_diff < self.actual_looseness) && (self.eqtb[(INT_BASE + LOOSENESS_CODE - ACTIVE_BASE) as usize].int() <= self.line_diff)) || ((self.line_diff > self.actual_looseness) && (self.eqtb[(INT_BASE + LOOSENESS_CODE - ACTIVE_BASE) as usize].int() >= self.line_diff)) {
self.best_bet = r;
self.actual_looseness = self.line_diff;
self.fewest_demerits = self.mem[(r + 2) as usize].int();
} else {
if (self.line_diff == self.actual_looseness) && (self.mem[(r + 2) as usize].int() < self.fewest_demerits) {
self.best_bet = r;
self.fewest_demerits = self.mem[(r + 2) as usize].int();
}
}
}
r = self.mem[r as usize].rh();
if r == (self.size.mem_top - 7) { break; } }
self.best_line = self.mem[(self.best_bet + 1) as usize].lh();
if (self.actual_looseness == self.eqtb[(INT_BASE + LOOSENESS_CODE - ACTIVE_BASE) as usize].int()) || self.final_pass {
break 'done_on1;
}
}
}
q = self.mem[(self.size.mem_top - 7) as usize].rh();
while q != (self.size.mem_top - 7) {
self.cur_p = self.mem[q as usize].rh();
if self.mem[q as usize].b0() == DELTA_NODE {
self.free_node(q, DELTA_NODE_SIZE);
} else {
self.free_node(q, self.active_node_size);
}
q = self.cur_p;
}
q = self.passive;
while q != 0 {
self.cur_p = self.mem[q as usize].rh();
self.free_node(q, PASSIVE_NODE_SIZE);
q = self.cur_p;
}
if !self.second_pass {
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.print_nl(946);
}
self.threshold = self.eqtb[(INT_BASE + TOLERANCE_CODE - ACTIVE_BASE) as usize].int();
self.second_pass = true;
self.final_pass = self.eqtb[(DIMEN_BASE + EMERGENCY_STRETCH_CODE - ACTIVE_BASE) as usize].int() <= 0;
} else {
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.print_nl(947);
}
let t128 = 1;
let t129 = self.background[1] + self.eqtb[(DIMEN_BASE + EMERGENCY_STRETCH_CODE - ACTIVE_BASE) as usize].int();
self.background[t128] = t129;
self.final_pass = true;
}
}
}
if self.eqtb[(INT_BASE + TRACING_PARAGRAPHS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.end_diagnostic(true);
self.normalize_selector();
}
if self.do_last_line_fit {
if self.mem[(self.best_bet + 3) as usize].int() == 0 {
self.do_last_line_fit = false;
} else {
q = self.new_spec(self.mem[(self.last_line_fill + 1) as usize].lh());
self.delete_glue_ref(self.mem[(self.last_line_fill + 1) as usize].lh());
let t130 = (q + WIDTH_OFFSET) as usize;
let t131 = (self.mem[(q + WIDTH_OFFSET) as usize].int() + self.mem[(self.best_bet + 3) as usize].int()) - self.mem[(self.best_bet + 4) as usize].int();
self.mem[t130].set_int(t131);
self.mem[(q + 2) as usize].set_int(0);
let t133 = (self.last_line_fill + 1) as usize;
self.mem[t133].set_lh(q);
}
}
self.post_line_break(d);
q = self.mem[(self.size.mem_top - 7) as usize].rh();
while q != (self.size.mem_top - 7) {
self.cur_p = self.mem[q as usize].rh();
if self.mem[q as usize].b0() == DELTA_NODE {
self.free_node(q, DELTA_NODE_SIZE);
} else {
self.free_node(q, self.active_node_size);
}
q = self.cur_p;
}
q = self.passive;
while q != 0 {
self.cur_p = self.mem[q as usize].rh();
self.free_node(q, PASSIVE_NODE_SIZE);
q = self.cur_p;
}
self.pack_begin_line = 0;
}

pub fn etex_enabled(&mut self, mut b: bool, mut j: i32, mut k: i32) -> bool {
let mut result: bool = Default::default();
if !b {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(689);
self.print_cmd_chr(j, k);
self.help_ptr = 1;
self.help_line[0] = 1311;
self.error();
}
result = b;
result }

pub fn show_save_groups(&mut self) {
let mut p: i32 = Default::default();
let mut m: i32 = Default::default();
let mut v: i32 = Default::default();
let mut l: i32 = Default::default();
let mut c: i32 = Default::default();
let mut a: i32 = Default::default();
let mut i: i32 = Default::default();
let mut j: i32 = Default::default();
let mut s: i32 = Default::default();
p = self.nest_ptr;
let t2 = p as usize;
let t3 = self.cur_list;
self.nest[t2] = t3;
v = self.save_ptr;
l = self.cur_level;
c = self.cur_group;
self.save_ptr = self.cur_boundary;
self.cur_level = self.cur_level - 1;
a = 1;
self.print_nl(339);
self.print_ln();
'done_on1: {
loop {
self.print_nl(368);
self.print_group(true);
if self.cur_group == BOTTOM_LEVEL {
break 'done_on1;
}
loop {
m = self.nest[p as usize].mode_field;
if p > 0 {
p = p - 1;
} else {
m = VMODE;
}
if m != HMODE { break; } }
self.print(287);
'found_on4: {
'found2_on4: {
'found1_on4: {
match self.cur_group {
1 => { // simple_group
p = p + 1;
break 'found2_on4;
}
2 | 3 => { // hbox_group, adjusted_hbox_group
s = 1072;
}
4 => { // vbox_group
s = 979;
}
5 => { // vtop_group
s = 1071;
}
6 => { // align_group
if a == 0 {
if m == (-VMODE) {
s = 523;
} else {
s = 542;
}
a = 1;
break 'found1_on4;
} else {
if a == 1 {
self.print(1348);
} else {
self.print_esc(911);
}
if p >= a {
p = p - a;
}
a = 0;
break 'found_on4;
}
}
7 => { // no_align_group
p = p + 1;
a = -1;
self.print_esc(530);
break 'found2_on4;
}
8 => { // output_group
self.print_esc(403);
break 'found_on4;
}
9 => { // math_group
break 'found2_on4;
}
10 | 13 => { // disc_group, math_choice_group
if self.cur_group == DISC_GROUP {
self.print_esc(354);
} else {
self.print_esc(528);
}
for t5 in 1..=3 { i = t5;
if i <= self.save_stack[(self.save_ptr + (-2)) as usize].int() {
self.print(871);
}
}
break 'found2_on4;
}
11 => { // insert_group
if self.save_stack[(self.save_ptr + (-2)) as usize].int() == 255 {
self.print_esc(357);
} else {
self.print_esc(331);
self.print_int(self.save_stack[(self.save_ptr + (-2)) as usize].int());
}
break 'found2_on4;
}
12 => { // vcenter_group
s = 543;
break 'found1_on4;
}
14 => { // semi_simple_group
p = p + 1;
self.print_esc(515);
break 'found_on4;
}
15 => { // math_shift_group
if m == MMODE {
self.print_char(36);
} else {
if self.nest[p as usize].mode_field == MMODE {
self.print_cmd_chr(EQ_NO, self.save_stack[(self.save_ptr + (-2)) as usize].int());
break 'found_on4;
}
}
self.print_char(36);
break 'found_on4;
}
16 => { // math_left_group
if self.mem[self.nest[(p + 1) as usize].etex_aux_field as usize].b0() == LEFT_NOAD {
self.print_esc(887);
} else {
self.print_esc(889);
}
break 'found_on4;
}
_ => {
}
}
i = self.save_stack[(self.save_ptr + (-4)) as usize].int();
if i != 0 {
if i < 1073741824 {
if self.nest[p as usize].mode_field.abs() == VMODE {
j = HMOVE;
} else {
j = VMOVE;
}
if i > 0 {
self.print_cmd_chr(j, 0);
} else {
self.print_cmd_chr(j, 1);
}
self.print_scaled(i.abs());
self.print(402);
} else {
if i < 1073807360 {
if i >= 1073774592 {
self.print_esc(1186);
i = i - (1073774592 - 1073741824);
}
self.print_esc(540);
self.print_int(i - 1073741824);
self.print_char(61);
} else {
self.print_cmd_chr(LEADER_SHIP, i - (1073807361 - A_LEADERS));
}
}
}
}
self.print_esc(s);
if self.save_stack[(self.save_ptr + (-2)) as usize].int() != 0 {
self.print_char(32);
if self.save_stack[(self.save_ptr + (-3)) as usize].int() == EXACTLY {
self.print(853);
} else {
self.print(854);
}
self.print_scaled(self.save_stack[(self.save_ptr + (-2)) as usize].int());
self.print(402);
}
}
self.print_char(123);
}
self.print_char(41);
self.cur_level = self.cur_level - 1;
self.cur_group = self.save_stack[self.save_ptr as usize].b1();
self.save_ptr = self.save_stack[self.save_ptr as usize].rh();
}
}
self.save_ptr = v;
self.cur_level = l;
self.cur_group = c;
}

pub fn new_interaction(&mut self) {
self.print_ln();
self.interaction = self.cur_chr;
if self.interaction == BATCH_MODE {
self.selector = NO_PRINT;
} else {
self.selector = TERM_ONLY;
}
if self.log_opened {
self.selector = self.selector + 2;
}
}

pub fn new_hyph_exceptions(&mut self) {
let mut n: i32 = Default::default();
let mut j: i32 = Default::default();
let mut h: i32 = Default::default();
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
self.scan_left_brace();
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.cur_lang = 0;
} else {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() > 255 {
self.cur_lang = 0;
} else {
self.cur_lang = self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int();
}
}
'not_found1_on1: {
if self.trie_not_ready {
self.hyph_index = 0;
break 'not_found1_on1;
}
if self.trie[(self.hyph_start + self.cur_lang) as usize].b1() != (self.cur_lang + MIN_QUARTERWORD) {
self.hyph_index = 0;
} else {
self.hyph_index = self.trie[(self.hyph_start + self.cur_lang) as usize].rh();
}
}
n = 0;
p = 0;
'exit_on1: {
loop {
self.get_x_token();
'reswitch_again2: loop {
match self.cur_cmd {
11 | 12 | 68 => { // letter, other_char, char_given
if self.cur_chr == 45 {
if n < 63 {
q = self.get_avail();
self.mem[q as usize].set_rh(p);
self.mem[q as usize].set_lh(n);
p = q;
}
} else {
if self.hyph_index == 0 {
let t5 = 0;
let t6 = self.eqtb[(LC_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
self.hc[t5] = t6;
} else {
if self.trie[(self.hyph_index + self.cur_chr) as usize].b1() != (self.cur_chr + MIN_QUARTERWORD) {
self.hc[0] = 0;
} else {
let t8 = 0;
let t9 = self.trie[(self.hyph_index + self.cur_chr) as usize].b0() - MIN_QUARTERWORD;
self.hc[t8] = t9;
}
}
if self.hc[0] == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(957);
self.help_ptr = 2;
self.help_line[1] = 958;
self.help_line[0] = 959;
self.error();
} else {
if n < 63 {
n = n + 1;
let t12 = n as usize;
let t13 = self.hc[0];
self.hc[t12] = t13;
}
}
}
}
16 => { // char_num
self.scan_char_num();
self.cur_chr = self.cur_val;
self.cur_cmd = CHAR_GIVEN;
continue 'reswitch_again2;
}
10 | 2 => { // spacer, right_brace
if n > 1 {
n = n + 1;
let t14 = n as usize;
let t15 = self.cur_lang;
self.hc[t14] = t15;
if (self.pool_ptr + n) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
h = 0;
for t16 in 1..=n { j = t16;
h = ((h + h) + self.hc[j as usize]) % HYPH_SIZE;
let t17 = self.pool_ptr as usize;
let t18 = (self.hc[j as usize]) as u8;
self.str_pool[t17] = t18;
self.pool_ptr = self.pool_ptr + 1;
}
s = self.make_string();
if self.hyph_count == HYPH_SIZE {
self.overflow(960, HYPH_SIZE);
}
self.hyph_count = self.hyph_count + 1;
while self.hyph_word[h as usize] != 0 {
k = self.hyph_word[h as usize];
'not_found_on19: {
'found_on19: {
if (self.str_start[(k + 1) as usize] - self.str_start[k as usize]) < (self.str_start[(s + 1) as usize] - self.str_start[s as usize]) {
break 'found_on19;
}
if (self.str_start[(k + 1) as usize] - self.str_start[k as usize]) > (self.str_start[(s + 1) as usize] - self.str_start[s as usize]) {
break 'not_found_on19;
}
u = self.str_start[k as usize];
v = self.str_start[s as usize];
loop {
if self.str_pool[u as usize] < self.str_pool[v as usize] {
break 'found_on19;
}
if self.str_pool[u as usize] > self.str_pool[v as usize] {
break 'not_found_on19;
}
u = u + 1;
v = v + 1;
if u == self.str_start[(k + 1) as usize] { break; } }
}
q = self.hyph_list[h as usize];
self.hyph_list[h as usize] = p;
p = q;
t = self.hyph_word[h as usize];
self.hyph_word[h as usize] = s;
s = t;
}
if h > 0 {
h = h - 1;
} else {
h = HYPH_SIZE;
}
}
self.hyph_word[h as usize] = s;
self.hyph_list[h as usize] = p;
}
if self.cur_cmd == RIGHT_BRACE {
break 'exit_on1;
}
n = 0;
p = 0;
}
_ => {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(689);
self.print_esc(953);
self.print(954);
self.help_ptr = 2;
self.help_line[1] = 955;
self.help_line[0] = 956;
self.error();
}
}
break; }
}
}
}

pub fn prune_page_top(&mut self, mut p: i32, mut s: bool) -> i32 {
let mut result: i32 = Default::default();
let mut prev_p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
prev_p = self.size.mem_top - 3;
self.mem[(self.size.mem_top - 3) as usize].set_rh(p);
while p != 0 {
match self.mem[p as usize].b0() {
0 | 1 | 2 => { // hlist_node, vlist_node, rule_node
q = self.new_skip_param(SPLIT_TOP_SKIP_CODE);
let t2 = prev_p as usize;
self.mem[t2].set_rh(q);
self.mem[q as usize].set_rh(p);
if self.mem[(self.temp_ptr + WIDTH_OFFSET) as usize].int() > self.mem[(p + HEIGHT_OFFSET) as usize].int() {
let t4 = (self.temp_ptr + WIDTH_OFFSET) as usize;
let t5 = self.mem[(self.temp_ptr + WIDTH_OFFSET) as usize].int() - self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t4].set_int(t5);
} else {
let t6 = (self.temp_ptr + WIDTH_OFFSET) as usize;
self.mem[t6].set_int(0);
}
p = 0;
}
8 | 4 | 3 => { // whatsit_node, mark_node, ins_node
prev_p = p;
p = self.mem[prev_p as usize].rh();
}
10 | 11 | 12 => { // glue_node, kern_node, penalty_node
q = p;
p = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(0);
let t8 = prev_p as usize;
self.mem[t8].set_rh(p);
if s {
if self.disc_ptr[(VSPLIT_CODE - COPY_CODE) as usize] == 0 {
self.disc_ptr[(VSPLIT_CODE - COPY_CODE) as usize] = q;
} else {
self.mem[r as usize].set_rh(q);
}
r = q;
} else {
self.flush_node_list(q);
}
}
_ => {
self.confusion(971);
}
}
}
result = self.mem[(self.size.mem_top - 3) as usize].rh();
result }

pub fn vert_break(&mut self, mut p: i32, mut h: i32, mut d: i32) -> i32 {
let mut result: i32 = Default::default();
let mut prev_p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut pi: i32 = Default::default();
let mut b: i32 = Default::default();
let mut least_cost: i32 = Default::default();
let mut best_place: i32 = Default::default();
let mut prev_dp: i32 = Default::default();
let mut t: i32 = Default::default();
prev_p = p;
least_cost = 1073741823;
self.active_width[0] = 0;
self.active_width[1] = 0;
self.active_width[2] = 0;
self.active_width[3] = 0;
self.active_width[4] = 0;
self.active_width[5] = 0;
prev_dp = 0;
'done_on1: {
loop {
'not_found_on8: {
'update_heights_on8: {
if p == 0 {
pi = EJECT_PENALTY;
} else {
match self.mem[p as usize].b0() {
0 | 1 | 2 => { // hlist_node, vlist_node, rule_node
let t9 = 0;
let t10 = (self.active_width[0] + prev_dp) + self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.active_width[t9] = t10;
prev_dp = self.mem[(p + DEPTH_OFFSET) as usize].int();
break 'not_found_on8;
}
8 => { // whatsit_node
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
let t11 = 0;
let t12 = (self.active_width[0] + prev_dp) + self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.active_width[t11] = t12;
prev_dp = self.mem[(p + DEPTH_OFFSET) as usize].int();
}
break 'not_found_on8;
}
10 => { // glue_node
if self.mem[prev_p as usize].b0() < MATH_NODE {
pi = 0;
} else {
break 'update_heights_on8;
}
}
11 => { // kern_node
if self.mem[p as usize].rh() == 0 {
t = PENALTY_NODE;
} else {
t = self.mem[self.mem[p as usize].rh() as usize].b0();
}
if t == GLUE_NODE {
pi = 0;
} else {
break 'update_heights_on8;
}
}
12 => { // penalty_node
pi = self.mem[(p + 1) as usize].int();
}
4 | 3 => { // mark_node, ins_node
break 'not_found_on8;
}
_ => {
self.confusion(972);
}
}
}
if pi < INF_PENALTY {
if self.active_width[0] < h {
if ((self.active_width[2] != 0) || (self.active_width[3] != 0)) || (self.active_width[4] != 0) {
b = 0;
} else {
b = self.badness(h - self.active_width[0], self.active_width[1]);
}
} else {
if (self.active_width[0] - h) > self.active_width[5] {
b = 1073741823;
} else {
b = self.badness(self.active_width[0] - h, self.active_width[5]);
}
}
if b < 1073741823 {
if pi <= EJECT_PENALTY {
b = pi;
} else {
if b < INF_BAD {
b = b + pi;
} else {
b = 100000;
}
}
}
if b <= least_cost {
best_place = p;
least_cost = b;
self.best_height_plus_depth = self.active_width[0] + prev_dp;
}
if (b == 1073741823) || (pi <= EJECT_PENALTY) {
break 'done_on1;
}
}
if (self.mem[p as usize].b0() < GLUE_NODE) || (self.mem[p as usize].b0() > KERN_NODE) {
break 'not_found_on8;
}
}
if self.mem[p as usize].b0() == KERN_NODE {
q = p;
} else {
q = self.mem[(p + 1) as usize].lh();
let t13 = (2 + self.mem[q as usize].b0() - 1) as usize;
let t14 = self.active_width[(2 + self.mem[q as usize].b0() - 1) as usize] + self.mem[(q + 2) as usize].int();
self.active_width[t13] = t14;
let t15 = 5;
let t16 = self.active_width[5] + self.mem[(q + 3) as usize].int();
self.active_width[t15] = t16;
if (self.mem[q as usize].b1() != NORMAL) && (self.mem[(q + 3) as usize].int() != 0) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(973);
self.help_ptr = 4;
self.help_line[3] = 974;
self.help_line[2] = 975;
self.help_line[1] = 976;
self.help_line[0] = 934;
self.error();
r = self.new_spec(q);
self.mem[r as usize].set_b1(NORMAL);
self.delete_glue_ref(q);
self.mem[(p + 1) as usize].set_lh(r);
q = r;
}
}
let t23 = 0;
let t24 = (self.active_width[0] + prev_dp) + self.mem[(q + WIDTH_OFFSET) as usize].int();
self.active_width[t23] = t24;
prev_dp = 0;
}
if prev_dp > d {
let t25 = 0;
let t26 = (self.active_width[0] + prev_dp) - d;
self.active_width[t25] = t26;
prev_dp = d;
}
prev_p = p;
p = self.mem[prev_p as usize].rh();
}
}
result = best_place;
result }

pub fn do_marks(&mut self, mut a: i32, mut l: i32, mut q: i32) -> bool {
let mut result: bool = Default::default();
let mut i: i32 = Default::default();
if l < 4 {
for t1 in 0..=15 { i = t1;
if (i & 1 != 0) {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].lh();
}
if self.cur_ptr != 0 {
if self.do_marks(a, l + 1, self.cur_ptr) {
if (i & 1 != 0) {
self.mem[((q + (i / 2)) + 1) as usize].set_rh(0);
} else {
self.mem[((q + (i / 2)) + 1) as usize].set_lh(0);
}
let t4 = q as usize;
let t5 = self.mem[q as usize].b1() - 1;
self.mem[t4].set_b1(t5);
}
}
}
if self.mem[q as usize].b1() == 0 {
self.free_node(q, INDEX_NODE_SIZE);
q = 0;
}
} else {
match a {
0 => { // 0
if self.mem[(q + 2) as usize].rh() != 0 {
self.delete_token_ref(self.mem[(q + 2) as usize].rh());
self.mem[(q + 2) as usize].set_rh(0);
self.delete_token_ref(self.mem[(q + 3) as usize].lh());
self.mem[(q + 3) as usize].set_lh(0);
}
}
1 => { // 1
if self.mem[(q + 2) as usize].lh() != 0 {
if self.mem[(q + 1) as usize].lh() != 0 {
self.delete_token_ref(self.mem[(q + 1) as usize].lh());
}
self.delete_token_ref(self.mem[(q + 1) as usize].rh());
self.mem[(q + 1) as usize].set_rh(0);
if self.mem[self.mem[(q + 2) as usize].lh() as usize].rh() == 0 {
self.delete_token_ref(self.mem[(q + 2) as usize].lh());
self.mem[(q + 2) as usize].set_lh(0);
} else {
let t10 = self.mem[(q + 2) as usize].lh() as usize;
let t11 = self.mem[self.mem[(q + 2) as usize].lh() as usize].lh() + 1;
self.mem[t10].set_lh(t11);
}
let t12 = (q + 1) as usize;
let t13 = self.mem[(q + 2) as usize].lh();
self.mem[t12].set_lh(t13);
}
}
2 => { // 2
if (self.mem[(q + 1) as usize].lh() != 0) && (self.mem[(q + 1) as usize].rh() == 0) {
let t14 = (q + 1) as usize;
let t15 = self.mem[(q + 1) as usize].lh();
self.mem[t14].set_rh(t15);
let t16 = self.mem[(q + 1) as usize].lh() as usize;
let t17 = self.mem[self.mem[(q + 1) as usize].lh() as usize].lh() + 1;
self.mem[t16].set_lh(t17);
}
}
3 => { // 3
for t18 in TOP_MARK_CODE..=SPLIT_BOT_MARK_CODE { i = t18;
if (i & 1 != 0) {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].rh();
} else {
self.cur_ptr = self.mem[((q + (i / 2)) + 1) as usize].lh();
}
if self.cur_ptr != 0 {
self.delete_token_ref(self.cur_ptr);
if (i & 1 != 0) {
self.mem[((q + (i / 2)) + 1) as usize].set_rh(0);
} else {
self.mem[((q + (i / 2)) + 1) as usize].set_lh(0);
}
}
}
}
_ => {
}
}
if self.mem[(q + 2) as usize].lh() == 0 {
if self.mem[(q + 3) as usize].lh() == 0 {
self.free_node(q, MARK_CLASS_NODE_SIZE);
q = 0;
}
}
}
result = q == 0;
result }

pub fn vsplit(&mut self, mut n: i32, mut h: i32) -> i32 {
let mut result: i32 = Default::default();
let mut v: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
self.cur_val = n;
if self.cur_val < 256 {
v = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
v = 0;
} else {
v = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
self.flush_node_list(self.disc_ptr[(VSPLIT_CODE - COPY_CODE) as usize]);
self.disc_ptr[(VSPLIT_CODE - COPY_CODE) as usize] = 0;
if self.sa_root[(MARK_VAL - INT_VAL) as usize] != 0 {
if self.do_marks(0, 0, self.sa_root[(MARK_VAL - INT_VAL) as usize]) {
self.sa_root[(MARK_VAL - INT_VAL) as usize] = 0;
}
}
if self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize] != 0 {
self.delete_token_ref(self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize]);
self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
self.delete_token_ref(self.cur_mark[(SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize]);
self.cur_mark[(SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
}
'exit_on1: {
if v == 0 {
result = 0;
break 'exit_on1;
}
if self.mem[v as usize].b0() != VLIST_NODE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(339);
self.print_esc(977);
self.print(978);
self.print_esc(979);
self.help_ptr = 2;
self.help_line[1] = 980;
self.help_line[0] = 981;
self.error();
result = 0;
break 'exit_on1;
}
q = self.vert_break(self.mem[(v + LIST_OFFSET) as usize].rh(), h, self.eqtb[(DIMEN_BASE + SPLIT_MAX_DEPTH_CODE - ACTIVE_BASE) as usize].int());
p = self.mem[(v + LIST_OFFSET) as usize].rh();
'done_on1: {
if p == q {
self.mem[(v + LIST_OFFSET) as usize].set_rh(0);
} else {
loop {
if self.mem[p as usize].b0() == MARK_NODE {
if self.mem[(p + 1) as usize].lh() != 0 {
self.find_sa_element(MARK_VAL, self.mem[(p + 1) as usize].lh(), true);
if self.mem[(self.cur_ptr + 2) as usize].rh() == 0 {
let t9 = (self.cur_ptr + 2) as usize;
let t10 = self.mem[(p + 1) as usize].rh();
self.mem[t9].set_rh(t10);
let t11 = self.mem[(p + 1) as usize].rh() as usize;
let t12 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t11].set_lh(t12);
} else {
self.delete_token_ref(self.mem[(self.cur_ptr + 3) as usize].lh());
}
let t13 = (self.cur_ptr + 3) as usize;
let t14 = self.mem[(p + 1) as usize].rh();
self.mem[t13].set_lh(t14);
let t15 = self.mem[(p + 1) as usize].rh() as usize;
let t16 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t15].set_lh(t16);
} else {
if self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize] == 0 {
let t17 = (SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize;
let t18 = self.mem[(p + 1) as usize].rh();
self.cur_mark[t17] = t18;
let t19 = (SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize;
let t20 = self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize];
self.cur_mark[t19] = t20;
let t21 = self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize] as usize;
let t22 = self.mem[self.cur_mark[(SPLIT_FIRST_MARK_CODE - TOP_MARK_CODE) as usize] as usize].lh() + 2;
self.mem[t21].set_lh(t22);
} else {
self.delete_token_ref(self.cur_mark[(SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize]);
let t23 = (SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize;
let t24 = self.mem[(p + 1) as usize].rh();
self.cur_mark[t23] = t24;
let t25 = self.cur_mark[(SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize] as usize;
let t26 = self.mem[self.cur_mark[(SPLIT_BOT_MARK_CODE - TOP_MARK_CODE) as usize] as usize].lh() + 1;
self.mem[t25].set_lh(t26);
}
}
}
if self.mem[p as usize].rh() == q {
self.mem[p as usize].set_rh(0);
break 'done_on1;
}
p = self.mem[p as usize].rh();
}
}
}
q = self.prune_page_top(q, self.eqtb[(INT_BASE + SAVING_VDISCARDS_CODE - ACTIVE_BASE) as usize].int() > 0);
p = self.mem[(v + LIST_OFFSET) as usize].rh();
self.free_node(v, BOX_NODE_SIZE);
if q != 0 {
q = self.vpackage(q, 0, ADDITIONAL, 1073741823);
}
if self.cur_val < 256 {
let t28 = (BOX_BASE + self.cur_val - ACTIVE_BASE) as usize;
self.eqtb[t28].set_rh(q);
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr != 0 {
let t29 = (self.cur_ptr + 1) as usize;
self.mem[t29].set_rh(q);
let t30 = (self.cur_ptr + 1) as usize;
let t31 = self.mem[(self.cur_ptr + 1) as usize].lh() + 1;
self.mem[t30].set_lh(t31);
self.delete_sa_ref(self.cur_ptr);
}
}
result = self.vpackage(p, h, EXACTLY, self.eqtb[(DIMEN_BASE + SPLIT_MAX_DEPTH_CODE - ACTIVE_BASE) as usize].int());
}
result }

pub fn freeze_page_specs(&mut self, mut s: i32) {
self.page_contents = s;
let t1 = 0;
let t2 = self.eqtb[(DIMEN_BASE + VSIZE_CODE - ACTIVE_BASE) as usize].int();
self.page_so_far[t1] = t2;
self.page_max_depth = self.eqtb[(DIMEN_BASE + MAX_DEPTH_CODE - ACTIVE_BASE) as usize].int();
self.page_so_far[7] = 0;
self.page_so_far[1] = 0;
self.page_so_far[2] = 0;
self.page_so_far[3] = 0;
self.page_so_far[4] = 0;
self.page_so_far[5] = 0;
self.page_so_far[6] = 0;
self.least_page_cost = 1073741823;
if self.eqtb[(INT_BASE + TRACING_PAGES_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.begin_diagnostic();
self.print_nl(999);
self.print_scaled(self.page_so_far[0]);
self.print(1000);
self.print_scaled(self.page_max_depth);
self.end_diagnostic(false);
}
}

pub fn box_error(&mut self, mut n: i32) {
self.error();
self.begin_diagnostic();
self.print_nl(847);
self.show_box(self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh());
self.end_diagnostic(true);
self.flush_node_list(self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh());
self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].set_rh(0);
}

pub fn ensure_vbox(&mut self, mut n: i32) {
let mut p: i32 = Default::default();
p = self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh();
if p != 0 {
if self.mem[p as usize].b0() == HLIST_NODE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1001);
self.help_ptr = 3;
self.help_line[2] = 1002;
self.help_line[1] = 1003;
self.help_line[0] = 1004;
self.box_error(n);
}
}
}

pub fn fire_up(&mut self, mut c: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut prev_p: i32 = Default::default();
let mut n: i32 = Default::default();
let mut wait: bool = Default::default();
let mut save_vbadness: i32 = Default::default();
let mut save_vfuzz: i32 = Default::default();
let mut save_split_top_skip: i32 = Default::default();
if self.mem[self.best_page_break as usize].b0() == PENALTY_NODE {
self.geq_word_define(INT_BASE + OUTPUT_PENALTY_CODE, self.mem[(self.best_page_break + 1) as usize].int());
let t2 = (self.best_page_break + 1) as usize;
self.mem[t2].set_int(INF_PENALTY);
} else {
self.geq_word_define(INT_BASE + OUTPUT_PENALTY_CODE, INF_PENALTY);
}
if self.sa_root[(MARK_VAL - INT_VAL) as usize] != 0 {
if self.do_marks(1, 0, self.sa_root[(MARK_VAL - INT_VAL) as usize]) {
self.sa_root[(MARK_VAL - INT_VAL) as usize] = 0;
}
}
if self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize] != 0 {
if self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] != 0 {
self.delete_token_ref(self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize]);
}
let t4 = (TOP_MARK_CODE - TOP_MARK_CODE) as usize;
let t5 = self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize];
self.cur_mark[t4] = t5;
let t6 = self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] as usize;
let t7 = self.mem[self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] as usize].lh() + 1;
self.mem[t6].set_lh(t7);
self.delete_token_ref(self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize]);
self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize] = 0;
}
if c == self.best_page_break {
self.best_page_break = 0;
}
if self.eqtb[(BOX_BASE + 255 - ACTIVE_BASE) as usize].rh() != 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(339);
self.print_esc(414);
self.print(1015);
self.help_ptr = 2;
self.help_line[1] = 1016;
self.help_line[0] = 1004;
self.box_error(255);
}
self.insert_penalties = 0;
save_split_top_skip = self.eqtb[(GLUE_BASE + SPLIT_TOP_SKIP_CODE - ACTIVE_BASE) as usize].rh();
if self.eqtb[(INT_BASE + HOLDING_INSERTS_CODE - ACTIVE_BASE) as usize].int() <= 0 {
r = self.mem[self.size.mem_top as usize].rh();
while r != self.size.mem_top {
if self.mem[(r + 2) as usize].lh() != 0 {
n = self.mem[r as usize].b1() - MIN_QUARTERWORD;
self.ensure_vbox(n);
if self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() == 0 {
let t11 = self.new_null_box();
let t12 = (BOX_BASE + n - ACTIVE_BASE) as usize;
self.eqtb[t12].set_rh(t11);
}
p = self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() + LIST_OFFSET;
while self.mem[p as usize].rh() != 0 {
p = self.mem[p as usize].rh();
}
self.mem[(r + 2) as usize].set_rh(p);
}
r = self.mem[r as usize].rh();
}
}
q = self.size.mem_top - 4;
self.mem[q as usize].set_rh(0);
prev_p = self.size.mem_top - 2;
p = self.mem[prev_p as usize].rh();
while p != self.best_page_break {
if self.mem[p as usize].b0() == INS_NODE {
if self.eqtb[(INT_BASE + HOLDING_INSERTS_CODE - ACTIVE_BASE) as usize].int() <= 0 {
r = self.mem[self.size.mem_top as usize].rh();
while self.mem[r as usize].b1() != self.mem[p as usize].b1() {
r = self.mem[r as usize].rh();
}
if self.mem[(r + 2) as usize].lh() == 0 {
wait = true;
} else {
wait = false;
s = self.mem[(r + 2) as usize].rh();
let t15 = s as usize;
let t16 = self.mem[(p + 4) as usize].lh();
self.mem[t15].set_rh(t16);
if self.mem[(r + 2) as usize].lh() == p {
if self.mem[r as usize].b0() == SPLIT_UP {
if (self.mem[(r + 1) as usize].lh() == p) && (self.mem[(r + 1) as usize].rh() != 0) {
while self.mem[s as usize].rh() != self.mem[(r + 1) as usize].rh() {
s = self.mem[s as usize].rh();
}
self.mem[s as usize].set_rh(0);
let t18 = (GLUE_BASE + SPLIT_TOP_SKIP_CODE - ACTIVE_BASE) as usize;
let t19 = self.mem[(p + 4) as usize].rh();
self.eqtb[t18].set_rh(t19);
let t20 = self.prune_page_top(self.mem[(r + 1) as usize].rh(), false);
let t21 = (p + 4) as usize;
self.mem[t21].set_lh(t20);
if self.mem[(p + 4) as usize].lh() != 0 {
self.temp_ptr = self.vpackage(self.mem[(p + 4) as usize].lh(), 0, ADDITIONAL, 1073741823);
let t22 = (p + HEIGHT_OFFSET) as usize;
let t23 = self.mem[(self.temp_ptr + HEIGHT_OFFSET) as usize].int() + self.mem[(self.temp_ptr + DEPTH_OFFSET) as usize].int();
self.mem[t22].set_int(t23);
self.free_node(self.temp_ptr, BOX_NODE_SIZE);
wait = true;
}
}
}
self.mem[(r + 2) as usize].set_lh(0);
n = self.mem[r as usize].b1() - MIN_QUARTERWORD;
self.temp_ptr = self.mem[(self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh() + LIST_OFFSET) as usize].rh();
self.free_node(self.eqtb[(BOX_BASE + n - ACTIVE_BASE) as usize].rh(), BOX_NODE_SIZE);
let t25 = self.vpackage(self.temp_ptr, 0, ADDITIONAL, 1073741823);
let t26 = (BOX_BASE + n - ACTIVE_BASE) as usize;
self.eqtb[t26].set_rh(t25);
} else {
while self.mem[s as usize].rh() != 0 {
s = self.mem[s as usize].rh();
}
self.mem[(r + 2) as usize].set_rh(s);
}
}
let t28 = prev_p as usize;
let t29 = self.mem[p as usize].rh();
self.mem[t28].set_rh(t29);
self.mem[p as usize].set_rh(0);
if wait {
self.mem[q as usize].set_rh(p);
q = p;
self.insert_penalties = self.insert_penalties + 1;
} else {
self.delete_glue_ref(self.mem[(p + 4) as usize].rh());
self.free_node(p, INS_NODE_SIZE);
}
p = prev_p;
}
} else {
if self.mem[p as usize].b0() == MARK_NODE {
if self.mem[(p + 1) as usize].lh() != 0 {
self.find_sa_element(MARK_VAL, self.mem[(p + 1) as usize].lh(), true);
if self.mem[(self.cur_ptr + 1) as usize].rh() == 0 {
let t32 = (self.cur_ptr + 1) as usize;
let t33 = self.mem[(p + 1) as usize].rh();
self.mem[t32].set_rh(t33);
let t34 = self.mem[(p + 1) as usize].rh() as usize;
let t35 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t34].set_lh(t35);
}
if self.mem[(self.cur_ptr + 2) as usize].lh() != 0 {
self.delete_token_ref(self.mem[(self.cur_ptr + 2) as usize].lh());
}
let t36 = (self.cur_ptr + 2) as usize;
let t37 = self.mem[(p + 1) as usize].rh();
self.mem[t36].set_lh(t37);
let t38 = self.mem[(p + 1) as usize].rh() as usize;
let t39 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t38].set_lh(t39);
} else {
if self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize] == 0 {
let t40 = (FIRST_MARK_CODE - TOP_MARK_CODE) as usize;
let t41 = self.mem[(p + 1) as usize].rh();
self.cur_mark[t40] = t41;
let t42 = self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize] as usize;
let t43 = self.mem[self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize] as usize].lh() + 1;
self.mem[t42].set_lh(t43);
}
if self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize] != 0 {
self.delete_token_ref(self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize]);
}
let t44 = (BOT_MARK_CODE - TOP_MARK_CODE) as usize;
let t45 = self.mem[(p + 1) as usize].rh();
self.cur_mark[t44] = t45;
let t46 = self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize] as usize;
let t47 = self.mem[self.cur_mark[(BOT_MARK_CODE - TOP_MARK_CODE) as usize] as usize].lh() + 1;
self.mem[t46].set_lh(t47);
}
}
}
prev_p = p;
p = self.mem[prev_p as usize].rh();
}
self.eqtb[(GLUE_BASE + SPLIT_TOP_SKIP_CODE - ACTIVE_BASE) as usize].set_rh(save_split_top_skip);
if p != 0 {
if self.mem[(self.size.mem_top - 1) as usize].rh() == 0 {
if self.nest_ptr == 0 {
self.cur_list.tail_field = self.page_tail;
} else {
let t49 = 0;
let t50 = self.page_tail;
self.nest[t49].tail_field = t50;
}
}
let t51 = self.page_tail as usize;
let t52 = self.mem[(self.size.mem_top - 1) as usize].rh();
self.mem[t51].set_rh(t52);
self.mem[(self.size.mem_top - 1) as usize].set_rh(p);
let t54 = prev_p as usize;
self.mem[t54].set_rh(0);
}
save_vbadness = self.eqtb[(INT_BASE + VBADNESS_CODE - ACTIVE_BASE) as usize].int();
self.eqtb[(INT_BASE + VBADNESS_CODE - ACTIVE_BASE) as usize].set_int(INF_BAD);
save_vfuzz = self.eqtb[(DIMEN_BASE + VFUZZ_CODE - ACTIVE_BASE) as usize].int();
self.eqtb[(DIMEN_BASE + VFUZZ_CODE - ACTIVE_BASE) as usize].set_int(1073741823);
let t57 = self.vpackage(self.mem[(self.size.mem_top - 2) as usize].rh(), self.best_size, EXACTLY, self.page_max_depth);
let t58 = (BOX_BASE + 255 - ACTIVE_BASE) as usize;
self.eqtb[t58].set_rh(t57);
self.eqtb[(INT_BASE + VBADNESS_CODE - ACTIVE_BASE) as usize].set_int(save_vbadness);
self.eqtb[(DIMEN_BASE + VFUZZ_CODE - ACTIVE_BASE) as usize].set_int(save_vfuzz);
if self.last_glue != 268435455 {
self.delete_glue_ref(self.last_glue);
}
self.page_contents = EMPTY;
self.page_tail = self.size.mem_top - 2;
self.mem[(self.size.mem_top - 2) as usize].set_rh(0);
self.last_glue = 268435455;
self.last_penalty = 0;
self.last_kern = 0;
self.last_node_type = -1;
self.page_so_far[7] = 0;
self.page_max_depth = 0;
if q != (self.size.mem_top - 4) {
let t63 = (self.size.mem_top - 2) as usize;
let t64 = self.mem[(self.size.mem_top - 4) as usize].rh();
self.mem[t63].set_rh(t64);
self.page_tail = q;
}
r = self.mem[self.size.mem_top as usize].rh();
while r != self.size.mem_top {
q = self.mem[r as usize].rh();
self.free_node(r, PAGE_INS_NODE_SIZE);
r = q;
}
self.mem[self.size.mem_top as usize].set_rh(self.size.mem_top);
if self.sa_root[(MARK_VAL - INT_VAL) as usize] != 0 {
if self.do_marks(2, 0, self.sa_root[(MARK_VAL - INT_VAL) as usize]) {
self.sa_root[(MARK_VAL - INT_VAL) as usize] = 0;
}
}
if (self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] != 0) && (self.cur_mark[(FIRST_MARK_CODE - TOP_MARK_CODE) as usize] == 0) {
let t67 = (FIRST_MARK_CODE - TOP_MARK_CODE) as usize;
let t68 = self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize];
self.cur_mark[t67] = t68;
let t69 = self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] as usize;
let t70 = self.mem[self.cur_mark[(TOP_MARK_CODE - TOP_MARK_CODE) as usize] as usize].lh() + 1;
self.mem[t69].set_lh(t70);
}
'exit_on1: {
if self.eqtb[(OUTPUT_ROUTINE_LOC - ACTIVE_BASE) as usize].rh() != 0 {
if self.dead_cycles >= self.eqtb[(INT_BASE + MAX_DEAD_CYCLES_CODE - ACTIVE_BASE) as usize].int() {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1017);
self.print_int(self.dead_cycles);
self.print(1018);
self.help_ptr = 3;
self.help_line[2] = 1019;
self.help_line[1] = 1020;
self.help_line[0] = 1021;
self.error();
} else {
self.output_active = true;
self.dead_cycles = self.dead_cycles + 1;
self.push_nest();
self.cur_list.mode_field = -VMODE;
self.cur_list.aux_field.set_int(-65536000);
self.cur_list.ml_field = -self.line;
self.begin_token_list(self.eqtb[(OUTPUT_ROUTINE_LOC - ACTIVE_BASE) as usize].rh(), OUTPUT_TEXT);
self.new_save_level(OUTPUT_GROUP);
self.normal_paragraph();
self.scan_left_brace();
break 'exit_on1;
}
}
if self.mem[(self.size.mem_top - 2) as usize].rh() != 0 {
if self.mem[(self.size.mem_top - 1) as usize].rh() == 0 {
if self.nest_ptr == 0 {
self.cur_list.tail_field = self.page_tail;
} else {
let t74 = 0;
let t75 = self.page_tail;
self.nest[t74].tail_field = t75;
}
} else {
let t76 = self.page_tail as usize;
let t77 = self.mem[(self.size.mem_top - 1) as usize].rh();
self.mem[t76].set_rh(t77);
}
let t78 = (self.size.mem_top - 1) as usize;
let t79 = self.mem[(self.size.mem_top - 2) as usize].rh();
self.mem[t78].set_rh(t79);
self.mem[(self.size.mem_top - 2) as usize].set_rh(0);
self.page_tail = self.size.mem_top - 2;
}
self.flush_node_list(self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize]);
self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize] = 0;
self.ship_out(self.eqtb[(BOX_BASE + 255 - ACTIVE_BASE) as usize].rh());
self.eqtb[(BOX_BASE + 255 - ACTIVE_BASE) as usize].set_rh(0);
}
}

pub fn app_space(&mut self) {
let mut q: i32 = Default::default();
if (self.cur_list.aux_field.lh() >= 2000) && (self.eqtb[(GLUE_BASE + XSPACE_SKIP_CODE - ACTIVE_BASE) as usize].rh() != self.size.mem_bot) {
q = self.new_param_glue(XSPACE_SKIP_CODE);
} else {
if self.eqtb[(GLUE_BASE + SPACE_SKIP_CODE - ACTIVE_BASE) as usize].rh() != self.size.mem_bot {
self.main_p = self.eqtb[(GLUE_BASE + SPACE_SKIP_CODE - ACTIVE_BASE) as usize].rh();
} else {
self.main_p = self.font_glue[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize];
if self.main_p == 0 {
self.main_p = self.new_spec(self.size.mem_bot);
self.main_k = self.param_base[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] + SPACE_CODE;
let t1 = (self.main_p + WIDTH_OFFSET) as usize;
let t2 = self.font_info[self.main_k as usize].int();
self.mem[t1].set_int(t2);
let t3 = (self.main_p + 2) as usize;
let t4 = self.font_info[(self.main_k + 1) as usize].int();
self.mem[t3].set_int(t4);
let t5 = (self.main_p + 3) as usize;
let t6 = self.font_info[(self.main_k + 2) as usize].int();
self.mem[t5].set_int(t6);
let t7 = (self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize;
let t8 = self.main_p;
self.font_glue[t7] = t8;
}
}
self.main_p = self.new_spec(self.main_p);
if self.cur_list.aux_field.lh() >= 2000 {
let t9 = (self.main_p + WIDTH_OFFSET) as usize;
let t10 = self.mem[(self.main_p + WIDTH_OFFSET) as usize].int() + self.font_info[(EXTRA_SPACE_CODE + self.param_base[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
self.mem[t9].set_int(t10);
}
let t11 = self.xn_over_d(self.mem[(self.main_p + 2) as usize].int(), self.cur_list.aux_field.lh(), 1000);
let t12 = (self.main_p + 2) as usize;
self.mem[t12].set_int(t11);
let t13 = self.xn_over_d(self.mem[(self.main_p + 3) as usize].int(), 1000, self.cur_list.aux_field.lh());
let t14 = (self.main_p + 3) as usize;
self.mem[t14].set_int(t13);
q = self.new_glue(self.main_p);
let t15 = self.main_p as usize;
self.mem[t15].set_rh(0);
}
let t16 = self.cur_list.tail_field as usize;
self.mem[t16].set_rh(q);
self.cur_list.tail_field = q;
}

pub fn insert_dollar_sign(&mut self) {
self.back_input();
self.cur_tok = MATH_SHIFT_TOKEN + 36;
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1029);
self.help_ptr = 2;
self.help_line[1] = 1030;
self.help_line[0] = 1031;
self.ins_error();
}

pub fn you_cant(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(694);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.print(1032);
self.print_mode(self.cur_list.mode_field);
}

pub fn report_illegal_case(&mut self) {
self.you_cant();
self.help_ptr = 4;
self.help_line[3] = 1033;
self.help_line[2] = 1034;
self.help_line[1] = 1035;
self.help_line[0] = 1036;
self.error();
}

pub fn privileged(&mut self) -> bool {
let mut result: bool = Default::default();
if self.cur_list.mode_field > 0 {
result = true;
} else {
self.report_illegal_case();
result = false;
}
result }

pub fn its_all_over(&mut self) -> bool {
let mut result: bool = Default::default();
'exit_on1: {
if self.privileged() {
if (((self.size.mem_top - 2) == self.page_tail) && (self.cur_list.head_field == self.cur_list.tail_field)) && (self.dead_cycles == 0) {
result = true;
break 'exit_on1;
}
self.back_input();
let t2 = self.new_null_box();
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(t2);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t4 = (self.cur_list.tail_field + WIDTH_OFFSET) as usize;
let t5 = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int();
self.mem[t4].set_int(t5);
let t6 = self.new_glue((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE);
let t7 = self.cur_list.tail_field as usize;
self.mem[t7].set_rh(t6);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t8 = self.new_penalty(-1073741824);
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_rh(t8);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.build_page();
}
result = false;
}
result }

pub fn append_glue(&mut self) {
let mut s: i32 = Default::default();
s = self.cur_chr;
match s {
0 => { // fil_code
self.cur_val = self.size.mem_bot + GLUE_SPEC_SIZE;
}
1 => { // fill_code
self.cur_val = (self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE;
}
2 => { // ss_code
self.cur_val = ((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE;
}
3 => { // fil_neg_code
self.cur_val = (((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE;
}
4 => { // skip_code
self.scan_glue(GLUE_VAL);
}
5 => { // mskip_code
self.scan_glue(MU_VAL);
}
_ => {
}
}
let t1 = self.new_glue(self.cur_val);
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
if s >= SKIP_CODE {
let t3 = self.cur_val as usize;
let t4 = self.mem[self.cur_val as usize].rh() - 1;
self.mem[t3].set_rh(t4);
if s > SKIP_CODE {
let t5 = self.cur_list.tail_field as usize;
self.mem[t5].set_b1(MU_GLUE);
}
}
}

pub fn append_kern(&mut self) {
let mut s: i32 = Default::default();
s = self.cur_chr;
self.scan_dimen(s == MU_GLUE, false, false);
let t1 = self.new_kern(self.cur_val);
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_b1(s);
}

pub fn off_save(&mut self) {
let mut p: i32 = Default::default();
if self.cur_group == BOTTOM_LEVEL {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(788);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.help_ptr = 1;
self.help_line[0] = 1054;
self.error();
} else {
self.back_input();
p = self.get_avail();
self.mem[(self.size.mem_top - 3) as usize].set_rh(p);
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(634);
match self.cur_group {
14 => { // semi_simple_group
self.mem[p as usize].set_lh(4095 + FROZEN_END_GROUP);
self.print_esc(519);
}
15 => { // math_shift_group
self.mem[p as usize].set_lh(MATH_SHIFT_TOKEN + 36);
self.print_char(36);
}
16 => { // math_left_group
self.mem[p as usize].set_lh(4095 + FROZEN_RIGHT);
let t6 = self.get_avail();
let t7 = p as usize;
self.mem[t7].set_rh(t6);
p = self.mem[p as usize].rh();
self.mem[p as usize].set_lh(OTHER_TOKEN + 46);
self.print_esc(1053);
}
_ => {
self.mem[p as usize].set_lh(RIGHT_BRACE_TOKEN + 125);
self.print_char(125);
}
}
self.print(635);
self.begin_token_list(self.mem[(self.size.mem_top - 3) as usize].rh(), INSERTED);
self.help_ptr = 5;
self.help_line[4] = 1048;
self.help_line[3] = 1049;
self.help_line[2] = 1050;
self.help_line[1] = 1051;
self.help_line[0] = 1052;
self.error();
}
}

pub fn extra_right_brace(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1059);
match self.cur_group {
14 => { // semi_simple_group
self.print_esc(519);
}
15 => { // math_shift_group
self.print_char(36);
}
16 => { // math_left_group
self.print_esc(888);
}
_ => {
}
}
self.help_ptr = 5;
self.help_line[4] = 1060;
self.help_line[3] = 1061;
self.help_line[2] = 1062;
self.help_line[1] = 1063;
self.help_line[0] = 1064;
self.error();
self.align_state = self.align_state + 1;
}

pub fn box_end(&mut self, mut box_context: i32) {
let mut p: i32 = Default::default();
let mut a: i32 = Default::default();
if box_context < 1073741824 {
if self.cur_box != 0 {
let t1 = (self.cur_box + 4) as usize;
self.mem[t1].set_int(box_context);
if self.cur_list.mode_field.abs() == VMODE {
self.append_to_vlist(self.cur_box);
if self.adjust_tail != 0 {
if (self.size.mem_top - 5) != self.adjust_tail {
let t2 = self.cur_list.tail_field as usize;
let t3 = self.mem[(self.size.mem_top - 5) as usize].rh();
self.mem[t2].set_rh(t3);
self.cur_list.tail_field = self.adjust_tail;
}
self.adjust_tail = 0;
}
if self.cur_list.mode_field > 0 {
self.build_page();
}
} else {
if self.cur_list.mode_field.abs() == HMODE {
self.cur_list.aux_field.set_lh(1000);
} else {
p = self.new_noad();
self.mem[(p + 1) as usize].set_rh(SUB_BOX);
let t5 = (p + 1) as usize;
let t6 = self.cur_box;
self.mem[t5].set_lh(t6);
self.cur_box = p;
}
let t7 = self.cur_list.tail_field as usize;
let t8 = self.cur_box;
self.mem[t7].set_rh(t8);
self.cur_list.tail_field = self.cur_box;
}
}
} else {
if box_context < 1073807360 {
if box_context < 1073774592 {
self.cur_val = box_context - 1073741824;
a = 0;
} else {
self.cur_val = box_context - 1073774592;
a = 4;
}
if self.cur_val < 256 {
if a >= 4 {
self.geq_define(BOX_BASE + self.cur_val, BOX_REF, self.cur_box);
} else {
self.eq_define(BOX_BASE + self.cur_val, BOX_REF, self.cur_box);
}
} else {
self.find_sa_element(4, self.cur_val, true);
if a >= 4 {
self.gsa_def(self.cur_ptr, self.cur_box);
} else {
self.sa_def(self.cur_ptr, self.cur_box);
}
}
} else {
if self.cur_box != 0 {
if box_context > 1073807360 {
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
if ((self.cur_cmd == HSKIP) && (self.cur_list.mode_field.abs() != VMODE)) || ((self.cur_cmd == VSKIP) && (self.cur_list.mode_field.abs() == VMODE)) {
self.append_glue();
let t9 = self.cur_list.tail_field as usize;
let t10 = box_context - (1073807361 - A_LEADERS);
self.mem[t9].set_b1(t10);
let t11 = (self.cur_list.tail_field + 1) as usize;
let t12 = self.cur_box;
self.mem[t11].set_rh(t12);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1077);
self.help_ptr = 3;
self.help_line[2] = 1078;
self.help_line[1] = 1079;
self.help_line[0] = 1080;
self.back_error();
self.flush_node_list(self.cur_box);
}
} else {
self.ship_out(self.cur_box);
}
}
}
}
}

pub fn begin_box(&mut self, mut box_context: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut fm: bool = Default::default();
let mut tx: i32 = Default::default();
let mut m: i32 = Default::default();
let mut k: i32 = Default::default();
let mut n: i32 = Default::default();
'exit_on1: {
match self.cur_chr {
0 => { // box_code
self.scan_register_num();
if self.cur_val < 256 {
self.cur_box = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
self.cur_box = 0;
} else {
self.cur_box = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
if self.cur_val < 256 {
let t2 = (BOX_BASE + self.cur_val - ACTIVE_BASE) as usize;
self.eqtb[t2].set_rh(0);
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr != 0 {
let t3 = (self.cur_ptr + 1) as usize;
self.mem[t3].set_rh(0);
let t4 = (self.cur_ptr + 1) as usize;
let t5 = self.mem[(self.cur_ptr + 1) as usize].lh() + 1;
self.mem[t4].set_lh(t5);
self.delete_sa_ref(self.cur_ptr);
}
}
}
1 => { // copy_code
self.scan_register_num();
if self.cur_val < 256 {
q = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
q = 0;
} else {
q = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
self.cur_box = self.copy_node_list(q);
}
2 => { // last_box_code
self.cur_box = 0;
if self.cur_list.mode_field.abs() == MMODE {
self.you_cant();
self.help_ptr = 1;
self.help_line[0] = 1082;
self.error();
} else {
if (self.cur_list.mode_field == VMODE) && (self.cur_list.head_field == self.cur_list.tail_field) {
self.you_cant();
self.help_ptr = 2;
self.help_line[1] = 1083;
self.help_line[0] = 1084;
self.error();
} else {
tx = self.cur_list.tail_field;
if !(tx >= self.hi_mem_min) {
if (self.mem[tx as usize].b0() == MATH_NODE) && (self.mem[tx as usize].b1() == END_M_CODE) {
r = self.cur_list.head_field;
loop {
q = r;
r = self.mem[q as usize].rh();
if r == tx { break; } }
tx = q;
}
}
'done_on9: {
if !(tx >= self.hi_mem_min) {
if (self.mem[tx as usize].b0() == HLIST_NODE) || (self.mem[tx as usize].b0() == VLIST_NODE) {
q = self.cur_list.head_field;
p = 0;
loop {
r = p;
p = q;
fm = false;
if !(q >= self.hi_mem_min) {
if self.mem[q as usize].b0() == DISC_NODE {
for t10 in 1..=self.mem[q as usize].b1() { m = t10;
p = self.mem[p as usize].rh();
}
if p == tx {
break 'done_on9;
}
} else {
if (self.mem[q as usize].b0() == MATH_NODE) && (self.mem[q as usize].b1() == BEGIN_M_CODE) {
fm = true;
}
}
}
q = self.mem[p as usize].rh();
if q == tx { break; } }
q = self.mem[tx as usize].rh();
self.mem[p as usize].set_rh(q);
self.mem[tx as usize].set_rh(0);
if q == 0 {
if fm {
self.confusion(1081);
} else {
self.cur_list.tail_field = p;
}
} else {
if fm {
self.cur_list.tail_field = r;
self.mem[r as usize].set_rh(0);
self.flush_node_list(p);
}
}
self.cur_box = tx;
let t14 = (self.cur_box + 4) as usize;
self.mem[t14].set_int(0);
}
}
}
}
}
}
3 => { // vsplit_code
self.scan_register_num();
n = self.cur_val;
if !self.scan_keyword(853) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1085);
self.help_ptr = 2;
self.help_line[1] = 1086;
self.help_line[0] = 1087;
self.error();
}
self.scan_dimen(false, false, false);
self.cur_box = self.vsplit(n, self.cur_val);
}
_ => {
k = self.cur_chr - VTOP_CODE;
let t17 = (self.save_ptr + 0) as usize;
self.save_stack[t17].set_int(box_context);
if k == HMODE {
if (box_context < 1073741824) && (self.cur_list.mode_field.abs() == VMODE) {
self.scan_spec(ADJUSTED_HBOX_GROUP, true);
} else {
self.scan_spec(HBOX_GROUP, true);
}
} else {
if k == VMODE {
self.scan_spec(VBOX_GROUP, true);
} else {
self.scan_spec(VTOP_GROUP, true);
k = VMODE;
}
self.normal_paragraph();
}
self.push_nest();
self.cur_list.mode_field = -k;
if k == VMODE {
self.cur_list.aux_field.set_int(-65536000);
if self.eqtb[(EVERY_VBOX_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_VBOX_LOC - ACTIVE_BASE) as usize].rh(), EVERY_VBOX_TEXT);
}
} else {
self.cur_list.aux_field.set_lh(1000);
if self.eqtb[(EVERY_HBOX_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_HBOX_LOC - ACTIVE_BASE) as usize].rh(), EVERY_HBOX_TEXT);
}
}
break 'exit_on1;
}
}
self.box_end(box_context);
}
}

pub fn scan_box(&mut self, mut box_context: i32) {
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
if self.cur_cmd == MAKE_BOX {
self.begin_box(box_context);
} else {
if (box_context >= 1073807361) && ((self.cur_cmd == HRULE) || (self.cur_cmd == VRULE)) {
self.cur_box = self.scan_rule_spec();
self.box_end(box_context);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1088);
self.help_ptr = 3;
self.help_line[2] = 1089;
self.help_line[1] = 1090;
self.help_line[0] = 1091;
self.back_error();
}
}
}

pub fn package(&mut self, mut c: i32) {
let mut h: i32 = Default::default();
let mut p: i32 = Default::default();
let mut d: i32 = Default::default();
d = self.eqtb[(DIMEN_BASE + BOX_MAX_DEPTH_CODE - ACTIVE_BASE) as usize].int();
self.unsave();
self.save_ptr = self.save_ptr - 3;
if self.cur_list.mode_field == (-HMODE) {
self.cur_box = self.hpack(self.mem[self.cur_list.head_field as usize].rh(), self.save_stack[(self.save_ptr + 2) as usize].int(), self.save_stack[(self.save_ptr + 1) as usize].int());
} else {
self.cur_box = self.vpackage(self.mem[self.cur_list.head_field as usize].rh(), self.save_stack[(self.save_ptr + 2) as usize].int(), self.save_stack[(self.save_ptr + 1) as usize].int(), d);
if c == VTOP_CODE {
h = 0;
p = self.mem[(self.cur_box + LIST_OFFSET) as usize].rh();
if p != 0 {
if self.mem[p as usize].b0() <= RULE_NODE {
h = self.mem[(p + HEIGHT_OFFSET) as usize].int();
}
}
let t1 = (self.cur_box + DEPTH_OFFSET) as usize;
let t2 = (self.mem[(self.cur_box + DEPTH_OFFSET) as usize].int() - h) + self.mem[(self.cur_box + HEIGHT_OFFSET) as usize].int();
self.mem[t1].set_int(t2);
let t3 = (self.cur_box + HEIGHT_OFFSET) as usize;
self.mem[t3].set_int(h);
}
}
self.pop_nest();
self.box_end(self.save_stack[(self.save_ptr + 0) as usize].int());
}

pub fn norm_min(&mut self, mut h: i32) -> i32 {
let mut result: i32 = Default::default();
if h <= 0 {
result = 1;
} else {
if h >= 63 {
result = 63;
} else {
result = h;
}
}
result }

pub fn new_graf(&mut self, mut indented: bool) {
self.cur_list.pg_field = 0;
if (self.cur_list.mode_field == VMODE) || (self.cur_list.head_field != self.cur_list.tail_field) {
let t1 = self.new_param_glue(PAR_SKIP_CODE);
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
self.push_nest();
self.cur_list.mode_field = HMODE;
self.cur_list.aux_field.set_lh(1000);
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.cur_lang = 0;
} else {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() > 255 {
self.cur_lang = 0;
} else {
self.cur_lang = self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int();
}
}
self.cur_list.aux_field.set_rh(self.cur_lang);
let t3 = (((self.norm_min(self.eqtb[(INT_BASE + LEFT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int()) * 64) + self.norm_min(self.eqtb[(INT_BASE + RIGHT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int())) * 65536) + self.cur_lang;
self.cur_list.pg_field = t3;
if indented {
let t4 = self.new_null_box();
self.cur_list.tail_field = t4;
let t5 = self.cur_list.head_field as usize;
let t6 = self.cur_list.tail_field;
self.mem[t5].set_rh(t6);
let t7 = (self.cur_list.tail_field + WIDTH_OFFSET) as usize;
let t8 = self.eqtb[(DIMEN_BASE + PAR_INDENT_CODE - ACTIVE_BASE) as usize].int();
self.mem[t7].set_int(t8);
}
if self.eqtb[(EVERY_PAR_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_PAR_LOC - ACTIVE_BASE) as usize].rh(), EVERY_PAR_TEXT);
}
if self.nest_ptr == 1 {
self.build_page();
}
}

pub fn indent_in_hmode(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
if self.cur_chr > 0 {
p = self.new_null_box();
let t1 = (p + WIDTH_OFFSET) as usize;
let t2 = self.eqtb[(DIMEN_BASE + PAR_INDENT_CODE - ACTIVE_BASE) as usize].int();
self.mem[t1].set_int(t2);
if self.cur_list.mode_field.abs() == HMODE {
self.cur_list.aux_field.set_lh(1000);
} else {
q = self.new_noad();
self.mem[(q + 1) as usize].set_rh(SUB_BOX);
self.mem[(q + 1) as usize].set_lh(p);
p = q;
}
let t5 = self.cur_list.tail_field as usize;
self.mem[t5].set_rh(p);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
}

pub fn head_for_vmode(&mut self) {
if self.cur_list.mode_field < 0 {
if self.cur_cmd != HRULE {
self.off_save();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(694);
self.print_esc(524);
self.print(1094);
self.help_ptr = 2;
self.help_line[1] = 1095;
self.help_line[0] = 1096;
self.error();
}
} else {
self.back_input();
self.cur_tok = self.par_token;
self.back_input();
self.cur_input.index_field = INSERTED;
}
}

pub fn end_graf(&mut self) {
if self.cur_list.mode_field == HMODE {
if self.cur_list.head_field == self.cur_list.tail_field {
self.pop_nest();
} else {
self.line_break(false);
}
if self.cur_list.etex_aux_field != 0 {
self.flush_list(self.cur_list.etex_aux_field);
self.cur_list.etex_aux_field = 0;
}
self.normal_paragraph();
self.error_count = 0;
}
}

pub fn begin_insert_or_adjust(&mut self) {
if self.cur_cmd == VADJUST {
self.cur_val = 255;
} else {
self.scan_eight_bit_int();
if self.cur_val == 255 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1097);
self.print_esc(331);
self.print_int(255);
self.help_ptr = 1;
self.help_line[0] = 1098;
self.error();
self.cur_val = 0;
}
}
let t2 = (self.save_ptr + 0) as usize;
let t3 = self.cur_val;
self.save_stack[t2].set_int(t3);
self.save_ptr = self.save_ptr + 1;
self.new_save_level(INSERT_GROUP);
self.scan_left_brace();
self.normal_paragraph();
self.push_nest();
self.cur_list.mode_field = -VMODE;
self.cur_list.aux_field.set_int(-65536000);
}

pub fn make_mark(&mut self) {
let mut p: i32 = Default::default();
let mut c: i32 = Default::default();
if self.cur_chr == 0 {
c = 0;
} else {
self.scan_register_num();
c = self.cur_val;
}
p = self.scan_toks(false, true);
p = self.get_node(SMALL_NODE_SIZE);
let t1 = (p + 1) as usize;
self.mem[t1].set_lh(c);
self.mem[p as usize].set_b0(MARK_NODE);
self.mem[p as usize].set_b1(0);
let t4 = (p + 1) as usize;
let t5 = self.def_ref;
self.mem[t4].set_rh(t5);
let t6 = self.cur_list.tail_field as usize;
self.mem[t6].set_rh(p);
self.cur_list.tail_field = p;
}

pub fn append_penalty(&mut self) {
self.scan_int();
let t1 = self.new_penalty(self.cur_val);
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
if self.cur_list.mode_field == VMODE {
self.build_page();
}
}

pub fn delete_last(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut fm: bool = Default::default();
let mut tx: i32 = Default::default();
let mut m: i32 = Default::default();
'exit_on1: {
if (self.cur_list.mode_field == VMODE) && (self.cur_list.tail_field == self.cur_list.head_field) {
if (self.cur_chr != GLUE_NODE) || (self.last_glue != 268435455) {
self.you_cant();
self.help_ptr = 2;
self.help_line[1] = 1083;
self.help_line[0] = 1099;
if self.cur_chr == KERN_NODE {
self.help_line[0] = 1100;
} else {
if self.cur_chr != GLUE_NODE {
self.help_line[0] = 1101;
}
}
self.error();
}
} else {
tx = self.cur_list.tail_field;
if !(tx >= self.hi_mem_min) {
if (self.mem[tx as usize].b0() == MATH_NODE) && (self.mem[tx as usize].b1() == END_M_CODE) {
r = self.cur_list.head_field;
loop {
q = r;
r = self.mem[q as usize].rh();
if r == tx { break; } }
tx = q;
}
}
if !(tx >= self.hi_mem_min) {
if self.mem[tx as usize].b0() == self.cur_chr {
q = self.cur_list.head_field;
p = 0;
loop {
r = p;
p = q;
fm = false;
if !(q >= self.hi_mem_min) {
if self.mem[q as usize].b0() == DISC_NODE {
for t6 in 1..=self.mem[q as usize].b1() { m = t6;
p = self.mem[p as usize].rh();
}
if p == tx {
break 'exit_on1;
}
} else {
if (self.mem[q as usize].b0() == MATH_NODE) && (self.mem[q as usize].b1() == BEGIN_M_CODE) {
fm = true;
}
}
}
q = self.mem[p as usize].rh();
if q == tx { break; } }
q = self.mem[tx as usize].rh();
self.mem[p as usize].set_rh(q);
self.mem[tx as usize].set_rh(0);
if q == 0 {
if fm {
self.confusion(1081);
} else {
self.cur_list.tail_field = p;
}
} else {
if fm {
self.cur_list.tail_field = r;
self.mem[r as usize].set_rh(0);
self.flush_node_list(p);
}
}
self.flush_node_list(tx);
}
}
}
}
}

pub fn unpackage(&mut self) {
let mut p: i32 = Default::default();
let mut c: i32 = Default::default();
'exit_on1: {
'done_on1: {
if self.cur_chr > COPY_CODE {
let t2 = self.cur_list.tail_field as usize;
let t3 = self.disc_ptr[(self.cur_chr - COPY_CODE) as usize];
self.mem[t2].set_rh(t3);
let t4 = (self.cur_chr - COPY_CODE) as usize;
self.disc_ptr[t4] = 0;
break 'done_on1;
}
c = self.cur_chr;
self.scan_register_num();
if self.cur_val < 256 {
p = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
p = 0;
} else {
p = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
if p == 0 {
break 'exit_on1;
}
if ((self.cur_list.mode_field.abs() == MMODE) || ((self.cur_list.mode_field.abs() == VMODE) && (self.mem[p as usize].b0() != VLIST_NODE))) || ((self.cur_list.mode_field.abs() == HMODE) && (self.mem[p as usize].b0() != HLIST_NODE)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1109);
self.help_ptr = 3;
self.help_line[2] = 1110;
self.help_line[1] = 1111;
self.help_line[0] = 1112;
self.error();
break 'exit_on1;
}
if c == COPY_CODE {
let t8 = self.copy_node_list(self.mem[(p + LIST_OFFSET) as usize].rh());
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_rh(t8);
} else {
let t10 = self.cur_list.tail_field as usize;
let t11 = self.mem[(p + LIST_OFFSET) as usize].rh();
self.mem[t10].set_rh(t11);
if self.cur_val < 256 {
let t12 = (BOX_BASE + self.cur_val - ACTIVE_BASE) as usize;
self.eqtb[t12].set_rh(0);
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr != 0 {
let t13 = (self.cur_ptr + 1) as usize;
self.mem[t13].set_rh(0);
let t14 = (self.cur_ptr + 1) as usize;
let t15 = self.mem[(self.cur_ptr + 1) as usize].lh() + 1;
self.mem[t14].set_lh(t15);
self.delete_sa_ref(self.cur_ptr);
}
}
self.free_node(p, BOX_NODE_SIZE);
}
}
while self.mem[self.cur_list.tail_field as usize].rh() != 0 {
p = self.mem[self.cur_list.tail_field as usize].rh();
if ((!(p >= self.hi_mem_min)) && (self.mem[p as usize].b0() == KERN_NODE)) && ((self.mem[p as usize].b1() == LEFT_MARGIN) || (self.mem[p as usize].b1() == RIGHT_MARGIN)) {
let t16 = self.cur_list.tail_field as usize;
let t17 = self.mem[p as usize].rh();
self.mem[t16].set_rh(t17);
self.free_node(p, SMALL_NODE_SIZE);
} else {
self.cur_list.tail_field = p;
}
}
}
}

pub fn append_italic_correction(&mut self) {
let mut p: i32 = Default::default();
let mut f: i32 = Default::default();
'exit_on1: {
if self.cur_list.tail_field != self.cur_list.head_field {
if self.cur_list.tail_field >= self.hi_mem_min {
p = self.cur_list.tail_field;
} else {
if self.mem[self.cur_list.tail_field as usize].b0() == LIGATURE_NODE {
p = self.cur_list.tail_field + 1;
} else {
break 'exit_on1;
}
}
f = self.mem[p as usize].b0();
let t2 = self.new_kern(self.font_info[(self.italic_base[(f - FONT_BASE) as usize] + ((self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[p as usize].b1()) as usize].b2() - MIN_QUARTERWORD) / 4)) as usize].int());
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(t2);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t4 = self.cur_list.tail_field as usize;
self.mem[t4].set_b1(EXPLICIT);
}
}
}

pub fn append_discretionary(&mut self) {
let mut c: i32 = Default::default();
let t1 = self.new_disc();
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
if self.cur_chr == 1 {
c = self.hyphen_char[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize];
if c >= 0 {
if c < 256 {
let t3 = self.new_character(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh(), c);
let t4 = (self.cur_list.tail_field + 1) as usize;
self.mem[t4].set_lh(t3);
}
}
} else {
self.save_ptr = self.save_ptr + 1;
let t5 = (self.save_ptr + (-1)) as usize;
self.save_stack[t5].set_int(0);
self.new_save_level(DISC_GROUP);
self.scan_left_brace();
self.push_nest();
self.cur_list.mode_field = -HMODE;
self.cur_list.aux_field.set_lh(1000);
}
}

pub fn build_discretionary(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut n: i32 = Default::default();
self.unsave();
q = self.cur_list.head_field;
p = self.mem[q as usize].rh();
n = 0;
'done_on1: {
while p != 0 {
if !(p >= self.hi_mem_min) {
if self.mem[p as usize].b0() > RULE_NODE {
if self.mem[p as usize].b0() != KERN_NODE {
if self.mem[p as usize].b0() != LIGATURE_NODE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1119);
self.help_ptr = 1;
self.help_line[0] = 1120;
self.error();
self.begin_diagnostic();
self.print_nl(1121);
self.show_box(p);
self.end_diagnostic(true);
self.flush_node_list(p);
self.mem[q as usize].set_rh(0);
break 'done_on1;
}
}
}
}
q = p;
p = self.mem[q as usize].rh();
n = n + 1;
}
}
p = self.mem[self.cur_list.head_field as usize].rh();
self.pop_nest();
'exit_on1: {
match self.save_stack[(self.save_ptr + (-1)) as usize].int() {
0 => { // 0
let t4 = (self.cur_list.tail_field + 1) as usize;
self.mem[t4].set_lh(p);
}
1 => { // 1
let t5 = (self.cur_list.tail_field + 1) as usize;
self.mem[t5].set_rh(p);
}
2 => { // 2
if (n > 0) && (self.cur_list.mode_field.abs() == MMODE) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1113);
self.print_esc(354);
self.help_ptr = 2;
self.help_line[1] = 1114;
self.help_line[0] = 1115;
self.flush_node_list(p);
n = 0;
self.error();
} else {
let t8 = self.cur_list.tail_field as usize;
self.mem[t8].set_rh(p);
}
if n <= MAX_QUARTERWORD {
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_b1(n);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1116);
self.help_ptr = 2;
self.help_line[1] = 1117;
self.help_line[0] = 1118;
self.error();
}
if n > 0 {
self.cur_list.tail_field = q;
}
self.save_ptr = self.save_ptr - 1;
break 'exit_on1;
}
_ => {
}
}
let t12 = (self.save_ptr + (-1)) as usize;
let t13 = self.save_stack[(self.save_ptr + (-1)) as usize].int() + 1;
self.save_stack[t12].set_int(t13);
self.new_save_level(DISC_GROUP);
self.scan_left_brace();
self.push_nest();
self.cur_list.mode_field = -HMODE;
self.cur_list.aux_field.set_lh(1000);
}
}

pub fn make_accent(&mut self) {
let mut s: f64 = Default::default();
let mut t: f64 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut f: i32 = Default::default();
let mut a: i32 = Default::default();
let mut h: i32 = Default::default();
let mut x: i32 = Default::default();
let mut w: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut i: Word = Default::default();
self.scan_char_num();
f = self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh();
p = self.new_character(f, self.cur_val);
if p != 0 {
x = self.font_info[(X_HEIGHT_CODE + self.param_base[(f - FONT_BASE) as usize]) as usize].int();
s = f64::from(self.font_info[(SLANT_CODE + self.param_base[(f - FONT_BASE) as usize]) as usize].int()) / 65536.0;
a = self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[p as usize].b1()) as usize].b0()) as usize].int();
self.do_assignments();
q = 0;
f = self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh();
if ((self.cur_cmd == LETTER) || (self.cur_cmd == OTHER_CHAR)) || (self.cur_cmd == CHAR_GIVEN) {
q = self.new_character(f, self.cur_chr);
} else {
if self.cur_cmd == CHAR_NUM {
self.scan_char_num();
q = self.new_character(f, self.cur_val);
} else {
self.back_input();
}
}
if q != 0 {
t = f64::from(self.font_info[(SLANT_CODE + self.param_base[(f - FONT_BASE) as usize]) as usize].int()) / 65536.0;
i = self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[q as usize].b1()) as usize];
w = self.font_info[(self.width_base[(f - FONT_BASE) as usize] + i.b0()) as usize].int();
h = self.font_info[(self.height_base[(f - FONT_BASE) as usize] + ((i.b1() - MIN_QUARTERWORD) / 16)) as usize].int();
if h != x {
p = self.hpack(p, 0, ADDITIONAL);
self.mem[(p + 4) as usize].set_int(x - h);
}
delta = round(((f64::from(w - a) / 2.0) + (f64::from(h) * t)) - (f64::from(x) * s));
r = self.new_kern(delta);
self.mem[r as usize].set_b1(ACC_KERN);
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(r);
self.mem[r as usize].set_rh(p);
let t5 = self.new_kern((-a) - delta);
self.cur_list.tail_field = t5;
let t6 = self.cur_list.tail_field as usize;
self.mem[t6].set_b1(ACC_KERN);
let t7 = p as usize;
let t8 = self.cur_list.tail_field;
self.mem[t7].set_rh(t8);
p = q;
}
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_rh(p);
self.cur_list.tail_field = p;
self.cur_list.aux_field.set_lh(1000);
}
}

pub fn align_error(&mut self) {
if self.align_state.abs() > 2 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1126);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
if self.cur_tok == (TAB_TOKEN + 38) {
self.help_ptr = 6;
self.help_line[5] = 1127;
self.help_line[4] = 1128;
self.help_line[3] = 1129;
self.help_line[2] = 1130;
self.help_line[1] = 1131;
self.help_line[0] = 1132;
} else {
self.help_ptr = 5;
self.help_line[4] = 1127;
self.help_line[3] = 1133;
self.help_line[2] = 1130;
self.help_line[1] = 1131;
self.help_line[0] = 1132;
}
self.error();
} else {
self.back_input();
if self.align_state < 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(666);
self.align_state = self.align_state + 1;
self.cur_tok = LEFT_BRACE_TOKEN + 123;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1122);
self.align_state = self.align_state - 1;
self.cur_tok = RIGHT_BRACE_TOKEN + 125;
}
self.help_ptr = 3;
self.help_line[2] = 1123;
self.help_line[1] = 1124;
self.help_line[0] = 1125;
self.ins_error();
}
}

pub fn no_align_error(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1126);
self.print_esc(530);
self.help_ptr = 2;
self.help_line[1] = 1134;
self.help_line[0] = 1135;
self.error();
}

pub fn omit_error(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1126);
self.print_esc(533);
self.help_ptr = 2;
self.help_line[1] = 1136;
self.help_line[0] = 1135;
self.error();
}

pub fn do_endv(&mut self) {
self.base_ptr = self.input_ptr;
let t1 = self.base_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
while ((self.input_stack[self.base_ptr as usize].index_field != V_TEMPLATE) && (self.input_stack[self.base_ptr as usize].loc_field == 0)) && (self.input_stack[self.base_ptr as usize].state_field == TOKEN_LIST) {
self.base_ptr = self.base_ptr - 1;
}
if ((self.input_stack[self.base_ptr as usize].index_field != V_TEMPLATE) || (self.input_stack[self.base_ptr as usize].loc_field != 0)) || (self.input_stack[self.base_ptr as usize].state_field != TOKEN_LIST) {
self.fatal_error(604);
}
if self.cur_group == ALIGN_GROUP {
self.end_graf();
if self.fin_col() {
self.fin_row();
}
} else {
self.off_save();
}
}

pub fn cs_error(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(788);
self.print_esc(508);
self.help_ptr = 1;
self.help_line[0] = 1138;
self.error();
}

pub fn push_math(&mut self, mut c: i32) {
self.push_nest();
self.cur_list.mode_field = -MMODE;
self.cur_list.aux_field.set_int(0);
self.new_save_level(c);
}

pub fn just_copy(&mut self, mut p: i32, mut h: i32, mut t: i32) {
let mut r: i32 = Default::default();
let mut words: i32 = Default::default();
while p != 0 {
words = 1;
'not_found_on1: {
'found_on1: {
if p >= self.hi_mem_min {
r = self.get_avail();
} else {
match self.mem[p as usize].b0() {
0 | 1 => { // hlist_node, vlist_node
r = self.get_node(BOX_NODE_SIZE);
let t2 = (r + 6) as usize;
let t3 = self.mem[(p + 6) as usize];
self.mem[t2] = t3;
let t4 = (r + 5) as usize;
let t5 = self.mem[(p + 5) as usize];
self.mem[t4] = t5;
words = 5;
self.mem[(r + LIST_OFFSET) as usize].set_rh(0);
}
2 => { // rule_node
r = self.get_node(RULE_NODE_SIZE);
words = RULE_NODE_SIZE;
}
6 => { // ligature_node
r = self.get_avail();
let t7 = r as usize;
let t8 = self.mem[(p + 1) as usize];
self.mem[t7] = t8;
break 'found_on1;
}
11 | 9 => { // kern_node, math_node
r = self.get_node(SMALL_NODE_SIZE);
words = SMALL_NODE_SIZE;
}
10 => { // glue_node
r = self.get_node(SMALL_NODE_SIZE);
let t9 = self.mem[(p + 1) as usize].lh() as usize;
let t10 = self.mem[self.mem[(p + 1) as usize].lh() as usize].rh() + 1;
self.mem[t9].set_rh(t10);
let t11 = (r + 1) as usize;
let t12 = self.mem[(p + 1) as usize].lh();
self.mem[t11].set_lh(t12);
self.mem[(r + 1) as usize].set_rh(0);
}
8 => { // whatsit_node
match self.mem[p as usize].b1() {
0 => { // open_node
r = self.get_node(OPEN_NODE_SIZE);
words = OPEN_NODE_SIZE;
}
1 | 3 => { // write_node, special_node
r = self.get_node(WRITE_NODE_SIZE);
let t14 = self.mem[(p + 1) as usize].rh() as usize;
let t15 = self.mem[self.mem[(p + 1) as usize].rh() as usize].lh() + 1;
self.mem[t14].set_lh(t15);
words = WRITE_NODE_SIZE;
}
2 | 4 => { // close_node, language_node
r = self.get_node(SMALL_NODE_SIZE);
words = SMALL_NODE_SIZE;
}
_ => {
r = self.get_node(LTX_NODE_SIZE);
words = LTX_NODE_SIZE;
}
}
}
_ => {
break 'not_found_on1;
}
}
}
while words > 0 {
words = words - 1;
let t16 = (r + words) as usize;
let t17 = self.mem[(p + words) as usize];
self.mem[t16] = t17;
}
}
self.mem[h as usize].set_rh(r);
h = r;
}
p = self.mem[p as usize].rh();
}
self.mem[h as usize].set_rh(t);
}

pub fn just_reverse(&mut self, mut p: i32) {
let mut l: i32 = Default::default();
let mut t: i32 = Default::default();
let mut q: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
m = 0;
n = 0;
if self.mem[(self.size.mem_top - 3) as usize].rh() == 0 {
self.just_copy(self.mem[p as usize].rh(), self.size.mem_top - 3, 0);
q = self.mem[(self.size.mem_top - 3) as usize].rh();
} else {
q = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(0);
self.flush_node_list(self.mem[(self.size.mem_top - 3) as usize].rh());
}
t = self.new_edge(self.cur_dir, 0);
l = t;
self.cur_dir = 1 - self.cur_dir;
'done_on1: {
'found_on1: {
while q != 0 {
if q >= self.hi_mem_min {
loop {
p = q;
q = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(l);
l = p;
if !(q >= self.hi_mem_min) { break; } }
} else {
p = q;
q = self.mem[p as usize].rh();
if self.mem[p as usize].b0() == MATH_NODE {
if (self.mem[p as usize].b1() & 1 != 0) {
if self.mem[self.lr_ptr as usize].lh() != ((L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE) {
self.mem[p as usize].set_b0(KERN_NODE);
self.lr_problems = self.lr_problems + 1;
} else {
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t5 = self.temp_ptr as usize;
let t6 = self.avail;
self.mem[t5].set_rh(t6);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
if n > 0 {
n = n - 1;
let t7 = p as usize;
let t8 = self.mem[p as usize].b1() - 1;
self.mem[t7].set_b1(t8);
} else {
if m > 0 {
m = m - 1;
} else {
break 'found_on1;
}
self.mem[p as usize].set_b0(KERN_NODE);
}
}
} else {
self.temp_ptr = self.get_avail();
let t10 = self.temp_ptr as usize;
let t11 = (L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t10].set_lh(t11);
let t12 = self.temp_ptr as usize;
let t13 = self.lr_ptr;
self.mem[t12].set_rh(t13);
self.lr_ptr = self.temp_ptr;
if (n > 0) || ((self.mem[p as usize].b1() / R_CODE) != self.cur_dir) {
n = n + 1;
let t14 = p as usize;
let t15 = self.mem[p as usize].b1() + 1;
self.mem[t14].set_b1(t15);
} else {
self.mem[p as usize].set_b0(KERN_NODE);
m = m + 1;
}
}
}
self.mem[p as usize].set_rh(l);
l = p;
}
}
break 'done_on1;
}
let t18 = (t + WIDTH_OFFSET) as usize;
let t19 = self.mem[(p + WIDTH_OFFSET) as usize].int();
self.mem[t18].set_int(t19);
self.mem[t as usize].set_rh(q);
self.free_node(p, SMALL_NODE_SIZE);
}
self.mem[(self.size.mem_top - 3) as usize].set_rh(l);
}

pub fn init_math(&mut self) {
let mut w: i32 = Default::default();
let mut j: i32 = Default::default();
let mut x: i32 = Default::default();
let mut l: i32 = Default::default();
let mut s: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut f: i32 = Default::default();
let mut n: i32 = Default::default();
let mut v: i32 = Default::default();
let mut d: i32 = Default::default();
self.get_token();
if (self.cur_cmd == MATH_SHIFT) && (self.cur_list.mode_field > 0) {
j = 0;
w = -1073741823;
if self.cur_list.head_field == self.cur_list.tail_field {
self.pop_nest();
if self.cur_list.etex_aux_field == 0 {
x = 0;
} else {
if self.mem[self.cur_list.etex_aux_field as usize].lh() >= R_CODE {
x = -1;
} else {
x = 1;
}
}
} else {
self.line_break(true);
if self.etex_mode == 1 {
if self.eqtb[(GLUE_BASE + RIGHT_SKIP_CODE - ACTIVE_BASE) as usize].rh() == self.size.mem_bot {
j = self.new_kern(0);
} else {
j = self.new_param_glue(RIGHT_SKIP_CODE);
}
if self.eqtb[(GLUE_BASE + LEFT_SKIP_CODE - ACTIVE_BASE) as usize].rh() == self.size.mem_bot {
p = self.new_kern(0);
} else {
p = self.new_param_glue(LEFT_SKIP_CODE);
}
self.mem[p as usize].set_rh(j);
j = self.new_null_box();
let t3 = (j + WIDTH_OFFSET) as usize;
let t4 = self.mem[(self.just_box + WIDTH_OFFSET) as usize].int();
self.mem[t3].set_int(t4);
let t5 = (j + 4) as usize;
let t6 = self.mem[(self.just_box + 4) as usize].int();
self.mem[t5].set_int(t6);
self.mem[(j + LIST_OFFSET) as usize].set_rh(p);
let t8 = (j + LIST_OFFSET) as usize;
let t9 = self.mem[(self.just_box + LIST_OFFSET) as usize].b1();
self.mem[t8].set_b1(t9);
let t10 = (j + LIST_OFFSET) as usize;
let t11 = self.mem[(self.just_box + LIST_OFFSET) as usize].b0();
self.mem[t10].set_b0(t11);
let t12 = (j + GLUE_OFFSET) as usize;
let t13 = self.mem[(self.just_box + GLUE_OFFSET) as usize].gr();
self.mem[t12].set_gr(t13);
}
v = self.mem[(self.just_box + 4) as usize].int();
if self.cur_list.etex_aux_field == 0 {
x = 0;
} else {
if self.mem[self.cur_list.etex_aux_field as usize].lh() >= R_CODE {
x = -1;
} else {
x = 1;
}
}
if x >= 0 {
p = self.mem[(self.just_box + LIST_OFFSET) as usize].rh();
self.mem[(self.size.mem_top - 3) as usize].set_rh(0);
} else {
v = (-v) - self.mem[(self.just_box + WIDTH_OFFSET) as usize].int();
p = self.new_math(0, BEGIN_L_CODE);
self.mem[(self.size.mem_top - 3) as usize].set_rh(p);
{ let t16 = self.mem[(self.just_box + LIST_OFFSET) as usize].rh(); let t17 = p; let t18 = self.new_math(0, END_L_CODE); self.just_copy(t16, t17, t18) };
self.cur_dir = RIGHT_TO_LEFT;
}
v = v + (2 * self.font_info[(QUAD_CODE + self.param_base[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int());
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.temp_ptr = self.get_avail();
let t19 = self.temp_ptr as usize;
self.mem[t19].set_lh(BEFORE);
let t20 = self.temp_ptr as usize;
let t21 = self.lr_ptr;
self.mem[t20].set_rh(t21);
self.lr_ptr = self.temp_ptr;
}
'done_on1: {
while p != 0 {
'not_found_on22: {
'found_on22: {
'reswitch_again22: loop {
if p >= self.hi_mem_min {
f = self.mem[p as usize].b0();
d = self.font_info[(self.width_base[(f - FONT_BASE) as usize] + self.font_info[(self.char_base[(f - FONT_BASE) as usize] + self.mem[p as usize].b1()) as usize].b0()) as usize].int();
break 'found_on22;
}
match self.mem[p as usize].b0() {
0 | 1 | 2 => { // hlist_node, vlist_node, rule_node
d = self.mem[(p + WIDTH_OFFSET) as usize].int();
break 'found_on22;
}
6 => { // ligature_node
let t23 = (self.size.mem_top - 12) as usize;
let t24 = self.mem[(p + 1) as usize];
self.mem[t23] = t24;
let t25 = (self.size.mem_top - 12) as usize;
let t26 = self.mem[p as usize].rh();
self.mem[t25].set_rh(t26);
p = self.size.mem_top - 12;
continue 'reswitch_again22;
}
11 => { // kern_node
d = self.mem[(p + WIDTH_OFFSET) as usize].int();
}
9 => { // math_node
d = self.mem[(p + WIDTH_OFFSET) as usize].int();
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
if (self.mem[p as usize].b1() & 1 != 0) {
if self.mem[self.lr_ptr as usize].lh() == ((L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE) {
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t27 = self.temp_ptr as usize;
let t28 = self.avail;
self.mem[t27].set_rh(t28);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
} else {
if self.mem[p as usize].b1() > L_CODE {
w = 1073741823;
break 'done_on1;
}
}
} else {
self.temp_ptr = self.get_avail();
let t29 = self.temp_ptr as usize;
let t30 = (L_CODE * (self.mem[p as usize].b1() / L_CODE)) + END_M_CODE;
self.mem[t29].set_lh(t30);
let t31 = self.temp_ptr as usize;
let t32 = self.lr_ptr;
self.mem[t31].set_rh(t32);
self.lr_ptr = self.temp_ptr;
if (self.mem[p as usize].b1() / R_CODE) != self.cur_dir {
self.just_reverse(p);
p = self.size.mem_top - 3;
}
}
} else {
if self.mem[p as usize].b1() >= L_CODE {
w = 1073741823;
break 'done_on1;
}
}
}
14 => { // edge_node
d = self.mem[(p + WIDTH_OFFSET) as usize].int();
self.cur_dir = self.mem[p as usize].b1();
}
10 => { // glue_node
q = self.mem[(p + 1) as usize].lh();
d = self.mem[(q + WIDTH_OFFSET) as usize].int();
if self.mem[(self.just_box + LIST_OFFSET) as usize].b0() == STRETCHING {
if (self.mem[(self.just_box + LIST_OFFSET) as usize].b1() == self.mem[q as usize].b0()) && (self.mem[(q + 2) as usize].int() != 0) {
v = 1073741823;
}
} else {
if self.mem[(self.just_box + LIST_OFFSET) as usize].b0() == SHRINKING {
if (self.mem[(self.just_box + LIST_OFFSET) as usize].b1() == self.mem[q as usize].b1()) && (self.mem[(q + 3) as usize].int() != 0) {
v = 1073741823;
}
}
}
if self.mem[p as usize].b1() >= A_LEADERS {
break 'found_on22;
}
}
8 => { // whatsit_node
if (self.mem[p as usize].b1() >= LTX_BASE) && (self.mem[p as usize].b1() < (LTX_BASE + 2)) {
d = self.mem[(p + WIDTH_OFFSET) as usize].int();
} else {
d = 0;
}
}
_ => {
d = 0;
}
}
break; }
if v < 1073741823 {
v = v + d;
}
break 'not_found_on22;
}
if v < 1073741823 {
v = v + d;
w = v;
} else {
w = 1073741823;
break 'done_on1;
}
}
p = self.mem[p as usize].rh();
}
}
if self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0 {
while self.lr_ptr != 0 {
self.temp_ptr = self.lr_ptr;
self.lr_ptr = self.mem[self.temp_ptr as usize].rh();
let t33 = self.temp_ptr as usize;
let t34 = self.avail;
self.mem[t33].set_rh(t34);
self.avail = self.temp_ptr;
self.dyn_used = self.dyn_used - 1;
}
if self.lr_problems != 0 {
w = 1073741823;
self.lr_problems = 0;
}
}
self.cur_dir = LEFT_TO_RIGHT;
self.flush_node_list(self.mem[(self.size.mem_top - 3) as usize].rh());
}
if self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() == 0 {
if (self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int() != 0) && (((self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].int() >= 0) && ((self.cur_list.pg_field + 2) > self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].int())) || ((self.cur_list.pg_field + 1) < (-self.eqtb[(INT_BASE + HANG_AFTER_CODE - ACTIVE_BASE) as usize].int()))) {
l = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int() - self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int().abs();
if self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int() > 0 {
s = self.eqtb[(DIMEN_BASE + HANG_INDENT_CODE - ACTIVE_BASE) as usize].int();
} else {
s = 0;
}
} else {
l = self.eqtb[(DIMEN_BASE + HSIZE_CODE - ACTIVE_BASE) as usize].int();
s = 0;
}
} else {
n = self.mem[self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() as usize].lh();
if (self.cur_list.pg_field + 2) >= n {
p = self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * n);
} else {
p = self.eqtb[(PAR_SHAPE_LOC - ACTIVE_BASE) as usize].rh() + (2 * (self.cur_list.pg_field + 2));
}
s = self.mem[(p - 1) as usize].int();
l = self.mem[p as usize].int();
}
self.push_math(MATH_SHIFT_GROUP);
self.cur_list.mode_field = MMODE;
self.eq_word_define(INT_BASE + CUR_FAM_CODE, -1);
self.eq_word_define(DIMEN_BASE + PRE_DISPLAY_SIZE_CODE, w);
self.cur_list.etex_aux_field = j;
if self.etex_mode == 1 {
self.eq_word_define(INT_BASE + PRE_DISPLAY_DIRECTION_CODE, x);
}
self.eq_word_define(DIMEN_BASE + DISPLAY_WIDTH_CODE, l);
self.eq_word_define(DIMEN_BASE + DISPLAY_INDENT_CODE, s);
if self.eqtb[(EVERY_DISPLAY_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_DISPLAY_LOC - ACTIVE_BASE) as usize].rh(), EVERY_DISPLAY_TEXT);
}
if self.nest_ptr == 1 {
self.build_page();
}
} else {
self.back_input();
self.push_math(MATH_SHIFT_GROUP);
self.eq_word_define(INT_BASE + CUR_FAM_CODE, -1);
if self.eqtb[(EVERY_MATH_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_MATH_LOC - ACTIVE_BASE) as usize].rh(), EVERY_MATH_TEXT);
}
}
}

pub fn start_eq_no(&mut self) {
let t1 = (self.save_ptr + 0) as usize;
let t2 = self.cur_chr;
self.save_stack[t1].set_int(t2);
self.save_ptr = self.save_ptr + 1;
self.push_math(MATH_SHIFT_GROUP);
self.eq_word_define(INT_BASE + CUR_FAM_CODE, -1);
if self.eqtb[(EVERY_MATH_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_MATH_LOC - ACTIVE_BASE) as usize].rh(), EVERY_MATH_TEXT);
}
}

pub fn scan_math(&mut self, mut p: i32) {
let mut c: i32 = Default::default();
'exit_on1: {
'restart_again1: loop {
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
'reswitch_again1: loop {
match self.cur_cmd {
11 | 12 | 68 => { // letter, other_char, char_given
c = self.eqtb[(MATH_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh() - 0;
if c == 32768 {
self.cur_cs = self.cur_chr + ACTIVE_BASE;
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
self.x_token();
self.back_input();
continue 'restart_again1;
}
}
16 => { // char_num
self.scan_char_num();
self.cur_chr = self.cur_val;
self.cur_cmd = CHAR_GIVEN;
continue 'reswitch_again1;
}
17 => { // math_char_num
self.scan_fifteen_bit_int();
c = self.cur_val;
}
69 => { // math_given
c = self.cur_chr;
}
15 => { // delim_num
self.scan_twenty_seven_bit_int();
c = self.cur_val / 4096;
}
_ => {
self.back_input();
self.scan_left_brace();
let t2 = (self.save_ptr + 0) as usize;
self.save_stack[t2].set_int(p);
self.save_ptr = self.save_ptr + 1;
self.push_math(MATH_GROUP);
break 'exit_on1;
}
}
break; }
break; }
self.mem[p as usize].set_rh(MATH_CHAR);
let t4 = p as usize;
let t5 = (c % 256) + MIN_QUARTERWORD;
self.mem[t4].set_b1(t5);
if (c >= 28672) && ((self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int() >= 0) && (self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int() < 16)) {
let t6 = p as usize;
let t7 = self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int();
self.mem[t6].set_b0(t7);
} else {
let t8 = p as usize;
let t9 = (c / 256) % 16;
self.mem[t8].set_b0(t9);
}
}
}

pub fn set_math_char(&mut self, mut c: i32) {
let mut p: i32 = Default::default();
if c >= 32768 {
self.cur_cs = self.cur_chr + ACTIVE_BASE;
self.cur_cmd = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].b0();
self.cur_chr = self.eqtb[(self.cur_cs - ACTIVE_BASE) as usize].rh();
self.x_token();
self.back_input();
} else {
p = self.new_noad();
self.mem[(p + 1) as usize].set_rh(MATH_CHAR);
let t2 = (p + 1) as usize;
let t3 = (c % 256) + MIN_QUARTERWORD;
self.mem[t2].set_b1(t3);
let t4 = (p + 1) as usize;
let t5 = (c / 256) % 16;
self.mem[t4].set_b0(t5);
if c >= 28672 {
if (self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int() >= 0) && (self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int() < 16) {
let t6 = (p + 1) as usize;
let t7 = self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int();
self.mem[t6].set_b0(t7);
}
self.mem[p as usize].set_b0(ORD_NOAD);
} else {
let t9 = p as usize;
let t10 = ORD_NOAD + (c / 4096);
self.mem[t9].set_b0(t10);
}
let t11 = self.cur_list.tail_field as usize;
self.mem[t11].set_rh(p);
self.cur_list.tail_field = p;
}
}

pub fn math_limit_switch(&mut self) {
'exit_on1: {
if self.cur_list.head_field != self.cur_list.tail_field {
if self.mem[self.cur_list.tail_field as usize].b0() == OP_NOAD {
let t2 = self.cur_list.tail_field as usize;
let t3 = self.cur_chr;
self.mem[t2].set_b1(t3);
break 'exit_on1;
}
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1142);
self.help_ptr = 1;
self.help_line[0] = 1143;
self.error();
}
}

pub fn scan_delimiter(&mut self, mut p: i32, mut r: bool) {
if r {
self.scan_twenty_seven_bit_int();
} else {
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
match self.cur_cmd {
11 | 12 => { // letter, other_char
self.cur_val = self.eqtb[(DEL_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].int();
}
15 => { // delim_num
self.scan_twenty_seven_bit_int();
}
_ => {
self.cur_val = -1;
}
}
}
if self.cur_val < 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1144);
self.help_ptr = 6;
self.help_line[5] = 1145;
self.help_line[4] = 1146;
self.help_line[3] = 1147;
self.help_line[2] = 1148;
self.help_line[1] = 1149;
self.help_line[0] = 1150;
self.back_error();
self.cur_val = 0;
}
let t7 = p as usize;
let t8 = (self.cur_val / 1048576) % 16;
self.mem[t7].set_b0(t8);
let t9 = p as usize;
let t10 = ((self.cur_val / 4096) % 256) + MIN_QUARTERWORD;
self.mem[t9].set_b1(t10);
let t11 = p as usize;
let t12 = (self.cur_val / 256) % 16;
self.mem[t11].set_b2(t12);
let t13 = p as usize;
let t14 = (self.cur_val % 256) + MIN_QUARTERWORD;
self.mem[t13].set_b3(t14);
}

pub fn math_radical(&mut self) {
let t1 = self.get_node(RADICAL_NOAD_SIZE);
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_b0(RADICAL_NOAD);
let t4 = self.cur_list.tail_field as usize;
self.mem[t4].set_b1(NORMAL);
let t5 = (self.cur_list.tail_field + 1) as usize;
let t6 = self.empty_field;
self.mem[t5] = t6;
let t7 = (self.cur_list.tail_field + 3) as usize;
let t8 = self.empty_field;
self.mem[t7] = t8;
let t9 = (self.cur_list.tail_field + 2) as usize;
let t10 = self.empty_field;
self.mem[t9] = t10;
self.scan_delimiter(self.cur_list.tail_field + 4, true);
self.scan_math(self.cur_list.tail_field + 1);
}

pub fn math_ac(&mut self) {
if self.cur_cmd == ACCENT {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1151);
self.print_esc(526);
self.print(1152);
self.help_ptr = 2;
self.help_line[1] = 1153;
self.help_line[0] = 1154;
self.error();
}
let t3 = self.get_node(ACCENT_NOAD_SIZE);
let t4 = self.cur_list.tail_field as usize;
self.mem[t4].set_rh(t3);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t5 = self.cur_list.tail_field as usize;
self.mem[t5].set_b0(ACCENT_NOAD);
let t6 = self.cur_list.tail_field as usize;
self.mem[t6].set_b1(NORMAL);
let t7 = (self.cur_list.tail_field + 1) as usize;
let t8 = self.empty_field;
self.mem[t7] = t8;
let t9 = (self.cur_list.tail_field + 3) as usize;
let t10 = self.empty_field;
self.mem[t9] = t10;
let t11 = (self.cur_list.tail_field + 2) as usize;
let t12 = self.empty_field;
self.mem[t11] = t12;
let t13 = (self.cur_list.tail_field + 4) as usize;
self.mem[t13].set_rh(MATH_CHAR);
self.scan_fifteen_bit_int();
let t14 = (self.cur_list.tail_field + 4) as usize;
let t15 = (self.cur_val % 256) + MIN_QUARTERWORD;
self.mem[t14].set_b1(t15);
if (self.cur_val >= 28672) && ((self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int() >= 0) && (self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int() < 16)) {
let t16 = (self.cur_list.tail_field + 4) as usize;
let t17 = self.eqtb[(INT_BASE + CUR_FAM_CODE - ACTIVE_BASE) as usize].int();
self.mem[t16].set_b0(t17);
} else {
let t18 = (self.cur_list.tail_field + 4) as usize;
let t19 = (self.cur_val / 256) % 16;
self.mem[t18].set_b0(t19);
}
self.scan_math(self.cur_list.tail_field + 1);
}

pub fn append_choices(&mut self) {
let t1 = self.new_choice();
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.save_ptr = self.save_ptr + 1;
let t3 = (self.save_ptr + (-1)) as usize;
self.save_stack[t3].set_int(0);
self.push_math(MATH_CHOICE_GROUP);
self.scan_left_brace();
}

pub fn fin_mlist(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
if self.cur_list.aux_field.int() != 0 {
let t1 = (self.cur_list.aux_field.int() + 3) as usize;
self.mem[t1].set_rh(SUB_MLIST);
let t2 = (self.cur_list.aux_field.int() + 3) as usize;
let t3 = self.mem[self.cur_list.head_field as usize].rh();
self.mem[t2].set_lh(t3);
if p == 0 {
q = self.cur_list.aux_field.int();
} else {
q = self.mem[(self.cur_list.aux_field.int() + 2) as usize].lh();
if (self.mem[q as usize].b0() != LEFT_NOAD) || (self.cur_list.etex_aux_field == 0) {
self.confusion(888);
}
let t4 = (self.cur_list.aux_field.int() + 2) as usize;
let t5 = self.mem[self.cur_list.etex_aux_field as usize].rh();
self.mem[t4].set_lh(t5);
let t6 = self.cur_list.etex_aux_field as usize;
let t7 = self.cur_list.aux_field.int();
self.mem[t6].set_rh(t7);
let t8 = self.cur_list.aux_field.int() as usize;
self.mem[t8].set_rh(p);
}
} else {
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_rh(p);
q = self.mem[self.cur_list.head_field as usize].rh();
}
self.pop_nest();
result = q;
result }

pub fn build_choices(&mut self) {
let mut p: i32 = Default::default();
self.unsave();
p = self.fin_mlist(0);
'exit_on1: {
match self.save_stack[(self.save_ptr + (-1)) as usize].int() {
0 => { // 0
let t2 = (self.cur_list.tail_field + 1) as usize;
self.mem[t2].set_lh(p);
}
1 => { // 1
let t3 = (self.cur_list.tail_field + 1) as usize;
self.mem[t3].set_rh(p);
}
2 => { // 2
let t4 = (self.cur_list.tail_field + 2) as usize;
self.mem[t4].set_lh(p);
}
3 => { // 3
let t5 = (self.cur_list.tail_field + 2) as usize;
self.mem[t5].set_rh(p);
self.save_ptr = self.save_ptr - 1;
break 'exit_on1;
}
_ => {
}
}
let t6 = (self.save_ptr + (-1)) as usize;
let t7 = self.save_stack[(self.save_ptr + (-1)) as usize].int() + 1;
self.save_stack[t6].set_int(t7);
self.push_math(MATH_CHOICE_GROUP);
self.scan_left_brace();
}
}

pub fn sub_sup(&mut self) {
let mut t: i32 = Default::default();
let mut p: i32 = Default::default();
t = EMPTY;
p = 0;
if self.cur_list.tail_field != self.cur_list.head_field {
if (self.mem[self.cur_list.tail_field as usize].b0() >= ORD_NOAD) && (self.mem[self.cur_list.tail_field as usize].b0() < LEFT_NOAD) {
p = ((self.cur_list.tail_field + 2) + self.cur_cmd) - SUP_MARK;
t = self.mem[p as usize].rh();
}
}
if (p == 0) || (t != EMPTY) {
let t1 = self.new_noad();
let t2 = self.cur_list.tail_field as usize;
self.mem[t2].set_rh(t1);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
p = ((self.cur_list.tail_field + 2) + self.cur_cmd) - SUP_MARK;
if t != EMPTY {
if self.cur_cmd == SUP_MARK {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1155);
self.help_ptr = 1;
self.help_line[0] = 1156;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1157);
self.help_ptr = 1;
self.help_line[0] = 1158;
}
self.error();
}
}
self.scan_math(p);
}

pub fn math_fraction(&mut self) {
let mut c: i32 = Default::default();
c = self.cur_chr;
if self.cur_list.aux_field.int() != 0 {
if c >= DELIMITED_CODE {
self.scan_delimiter(self.size.mem_top - 12, false);
self.scan_delimiter(self.size.mem_top - 12, false);
}
if (c % DELIMITED_CODE) == ABOVE_CODE {
self.scan_dimen(false, false, false);
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1165);
self.help_ptr = 3;
self.help_line[2] = 1166;
self.help_line[1] = 1167;
self.help_line[0] = 1168;
self.error();
} else {
let t4 = self.get_node(FRACTION_NOAD_SIZE);
self.cur_list.aux_field.set_int(t4);
let t5 = self.cur_list.aux_field.int() as usize;
self.mem[t5].set_b0(FRACTION_NOAD);
let t6 = self.cur_list.aux_field.int() as usize;
self.mem[t6].set_b1(NORMAL);
let t7 = (self.cur_list.aux_field.int() + 2) as usize;
self.mem[t7].set_rh(SUB_MLIST);
let t8 = (self.cur_list.aux_field.int() + 2) as usize;
let t9 = self.mem[self.cur_list.head_field as usize].rh();
self.mem[t8].set_lh(t9);
let t10 = (self.cur_list.aux_field.int() + 3) as usize;
let t11 = self.empty_field;
self.mem[t10] = t11;
let t12 = (self.cur_list.aux_field.int() + 4) as usize;
let t13 = self.null_delimiter;
self.mem[t12] = t13;
let t14 = (self.cur_list.aux_field.int() + 5) as usize;
let t15 = self.null_delimiter;
self.mem[t14] = t15;
let t16 = self.cur_list.head_field as usize;
self.mem[t16].set_rh(0);
self.cur_list.tail_field = self.cur_list.head_field;
if c >= DELIMITED_CODE {
self.scan_delimiter(self.cur_list.aux_field.int() + 4, false);
self.scan_delimiter(self.cur_list.aux_field.int() + 5, false);
}
match c % DELIMITED_CODE {
0 => { // above_code
self.scan_dimen(false, false, false);
let t17 = (self.cur_list.aux_field.int() + WIDTH_OFFSET) as usize;
let t18 = self.cur_val;
self.mem[t17].set_int(t18);
}
1 => { // over_code
let t19 = (self.cur_list.aux_field.int() + WIDTH_OFFSET) as usize;
self.mem[t19].set_int(1073741824);
}
2 => { // atop_code
let t20 = (self.cur_list.aux_field.int() + WIDTH_OFFSET) as usize;
self.mem[t20].set_int(0);
}
_ => {
}
}
}
}

pub fn math_left_right(&mut self) {
let mut t: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
t = self.cur_chr;
if (t != LEFT_NOAD) && (self.cur_group != MATH_LEFT_GROUP) {
if self.cur_group == MATH_SHIFT_GROUP {
self.scan_delimiter(self.size.mem_top - 12, false);
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(788);
if t == 1 {
self.print_esc(889);
self.help_ptr = 1;
self.help_line[0] = 1169;
} else {
self.print_esc(888);
self.help_ptr = 1;
self.help_line[0] = 1170;
}
self.error();
} else {
self.off_save();
}
} else {
p = self.new_noad();
self.mem[p as usize].set_b0(t);
self.scan_delimiter(p + 1, false);
if t == 1 {
self.mem[p as usize].set_b0(RIGHT_NOAD);
self.mem[p as usize].set_b1(1);
}
if t == LEFT_NOAD {
q = p;
} else {
q = self.fin_mlist(p);
self.unsave();
}
if t != RIGHT_NOAD {
self.push_math(MATH_LEFT_GROUP);
let t6 = self.cur_list.head_field as usize;
self.mem[t6].set_rh(q);
self.cur_list.tail_field = p;
self.cur_list.etex_aux_field = p;
} else {
let t7 = self.new_noad();
let t8 = self.cur_list.tail_field as usize;
self.mem[t8].set_rh(t7);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_b0(INNER_NOAD);
let t10 = (self.cur_list.tail_field + 1) as usize;
self.mem[t10].set_rh(SUB_MLIST);
let t11 = (self.cur_list.tail_field + 1) as usize;
self.mem[t11].set_lh(q);
}
}
}

pub fn app_display(&mut self, mut j: i32, mut b: i32, mut d: i32) {
let mut z: i32 = Default::default();
let mut s: i32 = Default::default();
let mut e: i32 = Default::default();
let mut x: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
let mut u: i32 = Default::default();
s = self.eqtb[(DIMEN_BASE + DISPLAY_INDENT_CODE - ACTIVE_BASE) as usize].int();
x = self.eqtb[(INT_BASE + PRE_DISPLAY_DIRECTION_CODE - ACTIVE_BASE) as usize].int();
if x == 0 {
self.mem[(b + 4) as usize].set_int(s + d);
} else {
z = self.eqtb[(DIMEN_BASE + DISPLAY_WIDTH_CODE - ACTIVE_BASE) as usize].int();
p = b;
if x > 0 {
e = (z - d) - self.mem[(p + WIDTH_OFFSET) as usize].int();
} else {
e = d;
d = (z - e) - self.mem[(p + WIDTH_OFFSET) as usize].int();
}
if j != 0 {
b = self.copy_node_list(j);
let t2 = (b + HEIGHT_OFFSET) as usize;
let t3 = self.mem[(p + HEIGHT_OFFSET) as usize].int();
self.mem[t2].set_int(t3);
let t4 = (b + DEPTH_OFFSET) as usize;
let t5 = self.mem[(p + DEPTH_OFFSET) as usize].int();
self.mem[t4].set_int(t5);
s = s - self.mem[(b + 4) as usize].int();
d = d + s;
e = ((e + self.mem[(b + WIDTH_OFFSET) as usize].int()) - z) - s;
}
if (self.mem[p as usize].b1() - MIN_QUARTERWORD) == DLIST {
q = p;
} else {
r = self.mem[(p + LIST_OFFSET) as usize].rh();
self.free_node(p, BOX_NODE_SIZE);
if r == 0 {
self.confusion(1372);
}
if x > 0 {
p = r;
loop {
q = r;
r = self.mem[r as usize].rh();
if r == 0 { break; } }
} else {
p = 0;
q = r;
loop {
t = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(p);
p = r;
r = t;
if r == 0 { break; } }
}
}
if j == 0 {
r = self.new_kern(0);
t = self.new_kern(0);
} else {
r = self.mem[(b + LIST_OFFSET) as usize].rh();
t = self.mem[r as usize].rh();
}
u = self.new_math(0, END_M_CODE);
if self.mem[t as usize].b0() == GLUE_NODE {
j = self.new_skip_param(RIGHT_SKIP_CODE);
self.mem[q as usize].set_rh(j);
self.mem[j as usize].set_rh(u);
j = self.mem[(t + 1) as usize].lh();
let t9 = self.temp_ptr as usize;
let t10 = self.mem[j as usize].b0();
self.mem[t9].set_b0(t10);
let t11 = self.temp_ptr as usize;
let t12 = self.mem[j as usize].b1();
self.mem[t11].set_b1(t12);
let t13 = (self.temp_ptr + WIDTH_OFFSET) as usize;
let t14 = e - self.mem[(j + WIDTH_OFFSET) as usize].int();
self.mem[t13].set_int(t14);
let t15 = (self.temp_ptr + 2) as usize;
let t16 = -self.mem[(j + 2) as usize].int();
self.mem[t15].set_int(t16);
let t17 = (self.temp_ptr + 3) as usize;
let t18 = -self.mem[(j + 3) as usize].int();
self.mem[t17].set_int(t18);
self.mem[u as usize].set_rh(t);
} else {
self.mem[(t + WIDTH_OFFSET) as usize].set_int(e);
self.mem[t as usize].set_rh(u);
self.mem[q as usize].set_rh(t);
}
u = self.new_math(0, BEGIN_M_CODE);
if self.mem[r as usize].b0() == GLUE_NODE {
j = self.new_skip_param(LEFT_SKIP_CODE);
self.mem[u as usize].set_rh(j);
self.mem[j as usize].set_rh(p);
j = self.mem[(r + 1) as usize].lh();
let t25 = self.temp_ptr as usize;
let t26 = self.mem[j as usize].b0();
self.mem[t25].set_b0(t26);
let t27 = self.temp_ptr as usize;
let t28 = self.mem[j as usize].b1();
self.mem[t27].set_b1(t28);
let t29 = (self.temp_ptr + WIDTH_OFFSET) as usize;
let t30 = d - self.mem[(j + WIDTH_OFFSET) as usize].int();
self.mem[t29].set_int(t30);
let t31 = (self.temp_ptr + 2) as usize;
let t32 = -self.mem[(j + 2) as usize].int();
self.mem[t31].set_int(t32);
let t33 = (self.temp_ptr + 3) as usize;
let t34 = -self.mem[(j + 3) as usize].int();
self.mem[t33].set_int(t34);
self.mem[r as usize].set_rh(u);
} else {
self.mem[(r + WIDTH_OFFSET) as usize].set_int(d);
self.mem[r as usize].set_rh(p);
self.mem[u as usize].set_rh(r);
if j == 0 {
b = self.hpack(u, 0, ADDITIONAL);
self.mem[(b + 4) as usize].set_int(s);
} else {
self.mem[(b + LIST_OFFSET) as usize].set_rh(u);
}
}
}
self.append_to_vlist(b);
}

pub fn after_math(&mut self) {
let mut l: bool = Default::default();
let mut danger: bool = Default::default();
let mut m: i32 = Default::default();
let mut p: i32 = Default::default();
let mut a: i32 = Default::default();
let mut b: i32 = Default::default();
let mut w: i32 = Default::default();
let mut z: i32 = Default::default();
let mut e: i32 = Default::default();
let mut q: i32 = Default::default();
let mut d: i32 = Default::default();
let mut s: i32 = Default::default();
let mut g1: i32 = Default::default();
let mut g2: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
let mut j: i32 = Default::default();
danger = false;
if self.cur_list.mode_field == MMODE {
j = self.cur_list.etex_aux_field;
}
if ((self.font_params[(self.eqtb[((MATH_FONT_BASE + 2) + TEXT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHSY_PARAMS) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 2) + SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHSY_PARAMS)) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 2) + SCRIPT_SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHSY_PARAMS) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1171);
self.help_ptr = 3;
self.help_line[2] = 1172;
self.help_line[1] = 1173;
self.help_line[0] = 1174;
self.error();
self.flush_math();
danger = true;
} else {
if ((self.font_params[(self.eqtb[((MATH_FONT_BASE + 3) + TEXT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHEX_PARAMS) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 3) + SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHEX_PARAMS)) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 3) + SCRIPT_SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHEX_PARAMS) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1175);
self.help_ptr = 3;
self.help_line[2] = 1176;
self.help_line[1] = 1177;
self.help_line[0] = 1178;
self.error();
self.flush_math();
danger = true;
}
}
m = self.cur_list.mode_field;
l = false;
p = self.fin_mlist(0);
if self.cur_list.mode_field == (-m) {
self.get_x_token();
if self.cur_cmd != MATH_SHIFT {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1179);
self.help_ptr = 2;
self.help_line[1] = 1180;
self.help_line[0] = 1181;
self.back_error();
}
self.cur_mlist = p;
self.cur_style = TEXT_STYLE;
self.mlist_penalties = false;
self.mlist_to_hlist();
a = self.hpack(self.mem[(self.size.mem_top - 3) as usize].rh(), 0, ADDITIONAL);
self.mem[a as usize].set_b1(DLIST + MIN_QUARTERWORD);
self.unsave();
self.save_ptr = self.save_ptr - 1;
if self.save_stack[(self.save_ptr + 0) as usize].int() == 1 {
l = true;
}
danger = false;
if self.cur_list.mode_field == MMODE {
j = self.cur_list.etex_aux_field;
}
if ((self.font_params[(self.eqtb[((MATH_FONT_BASE + 2) + TEXT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHSY_PARAMS) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 2) + SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHSY_PARAMS)) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 2) + SCRIPT_SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHSY_PARAMS) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1171);
self.help_ptr = 3;
self.help_line[2] = 1172;
self.help_line[1] = 1173;
self.help_line[0] = 1174;
self.error();
self.flush_math();
danger = true;
} else {
if ((self.font_params[(self.eqtb[((MATH_FONT_BASE + 3) + TEXT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHEX_PARAMS) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 3) + SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHEX_PARAMS)) || (self.font_params[(self.eqtb[((MATH_FONT_BASE + 3) + SCRIPT_SCRIPT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] < TOTAL_MATHEX_PARAMS) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1175);
self.help_ptr = 3;
self.help_line[2] = 1176;
self.help_line[1] = 1177;
self.help_line[0] = 1178;
self.error();
self.flush_math();
danger = true;
}
}
m = self.cur_list.mode_field;
p = self.fin_mlist(0);
} else {
a = 0;
}
if m < 0 {
let t16 = self.new_math(self.eqtb[(DIMEN_BASE + MATH_SURROUND_CODE - ACTIVE_BASE) as usize].int(), BEFORE);
let t17 = self.cur_list.tail_field as usize;
self.mem[t17].set_rh(t16);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.cur_mlist = p;
self.cur_style = TEXT_STYLE;
self.mlist_penalties = self.cur_list.mode_field > 0;
self.mlist_to_hlist();
let t18 = self.cur_list.tail_field as usize;
let t19 = self.mem[(self.size.mem_top - 3) as usize].rh();
self.mem[t18].set_rh(t19);
while self.mem[self.cur_list.tail_field as usize].rh() != 0 {
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
let t20 = self.new_math(self.eqtb[(DIMEN_BASE + MATH_SURROUND_CODE - ACTIVE_BASE) as usize].int(), AFTER);
let t21 = self.cur_list.tail_field as usize;
self.mem[t21].set_rh(t20);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.cur_list.aux_field.set_lh(1000);
self.unsave();
} else {
if a == 0 {
self.get_x_token();
if self.cur_cmd != MATH_SHIFT {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1179);
self.help_ptr = 2;
self.help_line[1] = 1180;
self.help_line[0] = 1181;
self.back_error();
}
}
self.cur_mlist = p;
self.cur_style = DISPLAY_STYLE;
self.mlist_penalties = false;
self.mlist_to_hlist();
p = self.mem[(self.size.mem_top - 3) as usize].rh();
self.adjust_tail = self.size.mem_top - 5;
b = self.hpack(p, 0, ADDITIONAL);
p = self.mem[(b + LIST_OFFSET) as usize].rh();
t = self.adjust_tail;
self.adjust_tail = 0;
w = self.mem[(b + WIDTH_OFFSET) as usize].int();
z = self.eqtb[(DIMEN_BASE + DISPLAY_WIDTH_CODE - ACTIVE_BASE) as usize].int();
s = self.eqtb[(DIMEN_BASE + DISPLAY_INDENT_CODE - ACTIVE_BASE) as usize].int();
if self.eqtb[(INT_BASE + PRE_DISPLAY_DIRECTION_CODE - ACTIVE_BASE) as usize].int() < 0 {
s = (-s) - z;
}
if (a == 0) || danger {
e = 0;
q = 0;
} else {
e = self.mem[(a + WIDTH_OFFSET) as usize].int();
q = e + self.font_info[(6 + self.param_base[(self.eqtb[((MATH_FONT_BASE + 2) + TEXT_SIZE - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize]) as usize].int();
}
if (w + q) > z {
if (e != 0) && ((((((w - self.total_shrink[(NORMAL - NORMAL) as usize]) + q) <= z) || (self.total_shrink[(FIL - NORMAL) as usize] != 0)) || (self.total_shrink[(FILL - NORMAL) as usize] != 0)) || (self.total_shrink[(FILLL - NORMAL) as usize] != 0)) {
self.free_node(b, BOX_NODE_SIZE);
b = self.hpack(p, z - q, EXACTLY);
} else {
e = 0;
if w > z {
self.free_node(b, BOX_NODE_SIZE);
b = self.hpack(p, z, EXACTLY);
}
}
w = self.mem[(b + WIDTH_OFFSET) as usize].int();
}
self.mem[b as usize].set_b1(DLIST + MIN_QUARTERWORD);
d = self.half(z - w);
if (e > 0) && (d < (2 * e)) {
d = self.half((z - w) - e);
if p != 0 {
if !(p >= self.hi_mem_min) {
if self.mem[p as usize].b0() == GLUE_NODE {
d = 0;
}
}
}
}
let t25 = self.new_penalty(self.eqtb[(INT_BASE + PRE_DISPLAY_PENALTY_CODE - ACTIVE_BASE) as usize].int());
let t26 = self.cur_list.tail_field as usize;
self.mem[t26].set_rh(t25);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
if ((d + s) <= self.eqtb[(DIMEN_BASE + PRE_DISPLAY_SIZE_CODE - ACTIVE_BASE) as usize].int()) || l {
g1 = ABOVE_DISPLAY_SKIP_CODE;
g2 = BELOW_DISPLAY_SKIP_CODE;
} else {
g1 = ABOVE_DISPLAY_SHORT_SKIP_CODE;
g2 = BELOW_DISPLAY_SHORT_SKIP_CODE;
}
if l && (e == 0) {
self.app_display(j, a, 0);
let t27 = self.new_penalty(INF_PENALTY);
let t28 = self.cur_list.tail_field as usize;
self.mem[t28].set_rh(t27);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
} else {
let t29 = self.new_param_glue(g1);
let t30 = self.cur_list.tail_field as usize;
self.mem[t30].set_rh(t29);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
if e != 0 {
r = self.new_kern(((z - w) - e) - d);
if l {
self.mem[a as usize].set_rh(r);
self.mem[r as usize].set_rh(b);
b = a;
d = 0;
} else {
self.mem[b as usize].set_rh(r);
self.mem[r as usize].set_rh(a);
}
b = self.hpack(b, 0, ADDITIONAL);
}
self.app_display(j, b, d);
if ((a != 0) && (e == 0)) && (!l) {
let t35 = self.new_penalty(INF_PENALTY);
let t36 = self.cur_list.tail_field as usize;
self.mem[t36].set_rh(t35);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.app_display(j, a, z - self.mem[(a + WIDTH_OFFSET) as usize].int());
g2 = 0;
}
if t != (self.size.mem_top - 5) {
let t37 = self.cur_list.tail_field as usize;
let t38 = self.mem[(self.size.mem_top - 5) as usize].rh();
self.mem[t37].set_rh(t38);
self.cur_list.tail_field = t;
}
let t39 = self.new_penalty(self.eqtb[(INT_BASE + POST_DISPLAY_PENALTY_CODE - ACTIVE_BASE) as usize].int());
let t40 = self.cur_list.tail_field as usize;
self.mem[t40].set_rh(t39);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
if g2 > 0 {
let t41 = self.new_param_glue(g2);
let t42 = self.cur_list.tail_field as usize;
self.mem[t42].set_rh(t41);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
self.flush_node_list(j);
self.resume_after_display();
}
}

pub fn get_r_token(&mut self) {
'restart_again1: loop {
loop {
self.get_token();
if self.cur_tok != SPACE_TOKEN { break; } }
if (self.cur_cs == 0) || (self.cur_cs > FROZEN_CONTROL_SEQUENCE) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1200);
self.help_ptr = 5;
self.help_line[4] = 1201;
self.help_line[3] = 1202;
self.help_line[2] = 1203;
self.help_line[1] = 1204;
self.help_line[0] = 1205;
if self.cur_cs == 0 {
self.back_input();
}
self.cur_tok = 4095 + FROZEN_PROTECTION;
self.ins_error();
continue 'restart_again1;
}
break; }
}

pub fn trap_zero_glue(&mut self) {
if ((self.mem[(self.cur_val + WIDTH_OFFSET) as usize].int() == 0) && (self.mem[(self.cur_val + 2) as usize].int() == 0)) && (self.mem[(self.cur_val + 3) as usize].int() == 0) {
let t1 = self.size.mem_bot as usize;
let t2 = self.mem[self.size.mem_bot as usize].rh() + 1;
self.mem[t1].set_rh(t2);
self.delete_glue_ref(self.cur_val);
self.cur_val = self.size.mem_bot;
}
}

pub fn do_register_command(&mut self, mut a: i32) {
let mut l: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut p: i32 = Default::default();
let mut e: bool = Default::default();
let mut w: i32 = Default::default();
q = self.cur_cmd;
e = false;
'exit_on1: {
'found_on1: {
if q != REGISTER {
self.get_x_token();
if (self.cur_cmd >= ASSIGN_INT) && (self.cur_cmd <= ASSIGN_MU_GLUE) {
l = self.cur_chr;
p = self.cur_cmd - ASSIGN_INT;
break 'found_on1;
}
if self.cur_cmd != REGISTER {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(694);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.print(695);
self.print_cmd_chr(q, 0);
self.help_ptr = 1;
self.help_line[0] = 1226;
self.error();
break 'exit_on1;
}
}
if (self.cur_chr < self.size.mem_bot) || (self.cur_chr > ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1)) {
l = self.cur_chr;
p = self.mem[l as usize].b0() / 16;
e = true;
} else {
p = self.cur_chr - self.size.mem_bot;
self.scan_register_num();
if self.cur_val > 255 {
self.find_sa_element(p, self.cur_val, true);
l = self.cur_ptr;
e = true;
} else {
match p {
0 => { // int_val
l = self.cur_val + COUNT_BASE;
}
1 => { // dimen_val
l = self.cur_val + SCALED_BASE;
}
2 => { // glue_val
l = self.cur_val + SKIP_BASE;
}
3 => { // mu_val
l = self.cur_val + MU_SKIP_BASE;
}
_ => {
}
}
}
}
}
if p < GLUE_VAL {
if e {
w = self.mem[(l + 2) as usize].int();
} else {
w = self.eqtb[(l - ACTIVE_BASE) as usize].int();
}
} else {
if e {
s = self.mem[(l + 1) as usize].rh();
} else {
s = self.eqtb[(l - ACTIVE_BASE) as usize].rh();
}
}
if q == REGISTER {
self.scan_optional_equals();
} else {
if self.scan_keyword(1222) {
}
}
self.arith_error = false;
if q < MULTIPLY {
if p < GLUE_VAL {
if p == INT_VAL {
self.scan_int();
} else {
self.scan_dimen(false, false, false);
}
if q == ADVANCE {
self.cur_val = self.cur_val + w;
}
} else {
self.scan_glue(p);
if q == ADVANCE {
q = self.new_spec(self.cur_val);
r = s;
self.delete_glue_ref(self.cur_val);
let t3 = (q + WIDTH_OFFSET) as usize;
let t4 = self.mem[(q + WIDTH_OFFSET) as usize].int() + self.mem[(r + WIDTH_OFFSET) as usize].int();
self.mem[t3].set_int(t4);
if self.mem[(q + 2) as usize].int() == 0 {
self.mem[q as usize].set_b0(NORMAL);
}
if self.mem[q as usize].b0() == self.mem[r as usize].b0() {
let t6 = (q + 2) as usize;
let t7 = self.mem[(q + 2) as usize].int() + self.mem[(r + 2) as usize].int();
self.mem[t6].set_int(t7);
} else {
if (self.mem[q as usize].b0() < self.mem[r as usize].b0()) && (self.mem[(r + 2) as usize].int() != 0) {
let t8 = (q + 2) as usize;
let t9 = self.mem[(r + 2) as usize].int();
self.mem[t8].set_int(t9);
let t10 = q as usize;
let t11 = self.mem[r as usize].b0();
self.mem[t10].set_b0(t11);
}
}
if self.mem[(q + 3) as usize].int() == 0 {
self.mem[q as usize].set_b1(NORMAL);
}
if self.mem[q as usize].b1() == self.mem[r as usize].b1() {
let t13 = (q + 3) as usize;
let t14 = self.mem[(q + 3) as usize].int() + self.mem[(r + 3) as usize].int();
self.mem[t13].set_int(t14);
} else {
if (self.mem[q as usize].b1() < self.mem[r as usize].b1()) && (self.mem[(r + 3) as usize].int() != 0) {
let t15 = (q + 3) as usize;
let t16 = self.mem[(r + 3) as usize].int();
self.mem[t15].set_int(t16);
let t17 = q as usize;
let t18 = self.mem[r as usize].b1();
self.mem[t17].set_b1(t18);
}
}
self.cur_val = q;
}
}
} else {
self.scan_int();
if p < GLUE_VAL {
if q == MULTIPLY {
if p == INT_VAL {
self.cur_val = self.mult_and_add(w, self.cur_val, 0, 2147483647);
} else {
self.cur_val = self.mult_and_add(w, self.cur_val, 0, 1073741823);
}
} else {
self.cur_val = self.x_over_n(w, self.cur_val);
}
} else {
r = self.new_spec(s);
if q == MULTIPLY {
let t19 = self.mult_and_add(self.mem[(s + WIDTH_OFFSET) as usize].int(), self.cur_val, 0, 1073741823);
let t20 = (r + WIDTH_OFFSET) as usize;
self.mem[t20].set_int(t19);
let t21 = self.mult_and_add(self.mem[(s + 2) as usize].int(), self.cur_val, 0, 1073741823);
let t22 = (r + 2) as usize;
self.mem[t22].set_int(t21);
let t23 = self.mult_and_add(self.mem[(s + 3) as usize].int(), self.cur_val, 0, 1073741823);
let t24 = (r + 3) as usize;
self.mem[t24].set_int(t23);
} else {
let t25 = self.x_over_n(self.mem[(s + WIDTH_OFFSET) as usize].int(), self.cur_val);
let t26 = (r + WIDTH_OFFSET) as usize;
self.mem[t26].set_int(t25);
let t27 = self.x_over_n(self.mem[(s + 2) as usize].int(), self.cur_val);
let t28 = (r + 2) as usize;
self.mem[t28].set_int(t27);
let t29 = self.x_over_n(self.mem[(s + 3) as usize].int(), self.cur_val);
let t30 = (r + 3) as usize;
self.mem[t30].set_int(t29);
}
self.cur_val = r;
}
}
if self.arith_error {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1223);
self.help_ptr = 2;
self.help_line[1] = 1224;
self.help_line[0] = 1225;
if p >= GLUE_VAL {
self.delete_glue_ref(self.cur_val);
}
self.error();
break 'exit_on1;
}
if p < GLUE_VAL {
if e {
if a >= 4 {
self.gsa_w_def(l, self.cur_val);
} else {
self.sa_w_def(l, self.cur_val);
}
} else {
if a >= 4 {
self.geq_word_define(l, self.cur_val);
} else {
self.eq_word_define(l, self.cur_val);
}
}
} else {
self.trap_zero_glue();
if e {
if a >= 4 {
self.gsa_def(l, self.cur_val);
} else {
self.sa_def(l, self.cur_val);
}
} else {
if a >= 4 {
self.geq_define(l, GLUE_REF, self.cur_val);
} else {
self.eq_define(l, GLUE_REF, self.cur_val);
}
}
}
}
}

pub fn alter_aux(&mut self) {
let mut c: i32 = Default::default();
if self.cur_chr != self.cur_list.mode_field.abs() {
self.report_illegal_case();
} else {
c = self.cur_chr;
self.scan_optional_equals();
if c == VMODE {
self.scan_dimen(false, false, false);
self.cur_list.aux_field.set_int(self.cur_val);
} else {
self.scan_int();
if (self.cur_val <= 0) || (self.cur_val > 32767) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1229);
self.help_ptr = 1;
self.help_line[0] = 1230;
self.int_error(self.cur_val);
} else {
self.cur_list.aux_field.set_lh(self.cur_val);
}
}
}
}

pub fn alter_prev_graf(&mut self) {
let mut p: i32 = Default::default();
let t1 = self.nest_ptr as usize;
let t2 = self.cur_list;
self.nest[t1] = t2;
p = self.nest_ptr;
while self.nest[p as usize].mode_field.abs() != VMODE {
p = p - 1;
}
self.scan_optional_equals();
self.scan_int();
if self.cur_val < 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(967);
self.print_esc(536);
self.help_ptr = 1;
self.help_line[0] = 1231;
self.int_error(self.cur_val);
} else {
let t4 = p as usize;
let t5 = self.cur_val;
self.nest[t4].pg_field = t5;
self.cur_list = self.nest[self.nest_ptr as usize];
}
}

pub fn alter_page_so_far(&mut self) {
let mut c: i32 = Default::default();
c = self.cur_chr;
self.scan_optional_equals();
self.scan_dimen(false, false, false);
let t1 = c as usize;
let t2 = self.cur_val;
self.page_so_far[t1] = t2;
}

pub fn alter_integer(&mut self) {
let mut c: i32 = Default::default();
c = self.cur_chr;
self.scan_optional_equals();
self.scan_int();
if c == 0 {
self.dead_cycles = self.cur_val;
} else {
if c == 2 {
if (self.cur_val < BATCH_MODE) || (self.cur_val > ERROR_STOP_MODE) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1357);
self.help_ptr = 2;
self.help_line[1] = 1358;
self.help_line[0] = 1359;
self.int_error(self.cur_val);
} else {
self.cur_chr = self.cur_val;
self.new_interaction();
}
} else {
self.insert_penalties = self.cur_val;
}
}
}

pub fn alter_box_dimen(&mut self) {
let mut c: i32 = Default::default();
let mut b: i32 = Default::default();
c = self.cur_chr;
self.scan_register_num();
if self.cur_val < 256 {
b = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
b = 0;
} else {
b = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
self.scan_optional_equals();
self.scan_dimen(false, false, false);
if b != 0 {
let t1 = (b + c) as usize;
let t2 = self.cur_val;
self.mem[t1].set_int(t2);
}
}

pub fn new_font(&mut self, mut a: i32) {
let mut u: i32 = Default::default();
let mut s: i32 = Default::default();
let mut f: i32 = Default::default();
let mut t: i32 = Default::default();
let mut old_setting: i32 = Default::default();
let mut flushable_string: i32 = Default::default();
if self.job_name == 0 {
self.open_log_file();
}
self.get_r_token();
u = self.cur_cs;
if u >= HASH_BASE {
t = self.hash[(u - HASH_BASE) as usize].rh();
} else {
if u >= SINGLE_BASE {
if u == NULL_CS {
t = 1235;
} else {
t = u - SINGLE_BASE;
}
} else {
old_setting = self.selector;
self.selector = NEW_STRING;
self.print(1235);
self.print(u - ACTIVE_BASE);
self.selector = old_setting;
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
t = self.make_string();
}
}
if a >= 4 {
self.geq_define(u, SET_FONT, FONT_BASE);
} else {
self.eq_define(u, SET_FONT, FONT_BASE);
}
self.scan_optional_equals();
self.scan_file_name();
self.name_in_progress = true;
if self.scan_keyword(1236) {
self.scan_dimen(false, false, false);
s = self.cur_val;
if (s <= 0) || (s >= 134217728) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1238);
self.print_scaled(s);
self.print(1239);
self.help_ptr = 2;
self.help_line[1] = 1240;
self.help_line[0] = 1241;
self.error();
s = 10 * 65536;
}
} else {
if self.scan_keyword(1237) {
self.scan_int();
s = -self.cur_val;
if (self.cur_val <= 0) || (self.cur_val > 32768) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(560);
self.help_ptr = 1;
self.help_line[0] = 561;
self.int_error(self.cur_val);
s = -1000;
}
} else {
s = -1000;
}
}
self.name_in_progress = false;
flushable_string = self.str_ptr - 1;
'common_ending_on1: {
for t5 in FONT_BASE + 1..=self.font_ptr { f = t5;
if self.str_eq_str(self.font_name[(f - FONT_BASE) as usize], self.cur_name) && self.str_eq_str(self.font_area[(f - FONT_BASE) as usize], self.cur_area) {
if self.cur_name == flushable_string {
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
self.cur_name = self.font_name[(f - FONT_BASE) as usize];
}
if s > 0 {
if s == self.font_size[(f - FONT_BASE) as usize] {
break 'common_ending_on1;
}
} else {
if self.font_size[(f - FONT_BASE) as usize] == self.xn_over_d(self.font_dsize[(f - FONT_BASE) as usize], -s, 1000) {
break 'common_ending_on1;
}
}
}
}
f = self.read_font_info(u, self.cur_name, self.cur_area, s);
}
if a >= 4 {
self.geq_define(u, SET_FONT, f);
} else {
self.eq_define(u, SET_FONT, f);
}
let t6 = (FONT_ID_BASE + f - ACTIVE_BASE) as usize;
let t7 = self.eqtb[(u - ACTIVE_BASE) as usize];
self.eqtb[t6] = t7;
let t8 = (FONT_ID_BASE + f - HASH_BASE) as usize;
self.hash[t8].set_rh(t);
}

pub fn prefixed_command(&mut self) {
let mut a: i32 = Default::default();
let mut f: i32 = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut n: i32 = Default::default();
let mut e: bool = Default::default();
a = 0;
'exit_on1: {
while self.cur_cmd == PREFIX {
if !((a / self.cur_chr) & 1 != 0) {
a = a + self.cur_chr;
}
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
if self.cur_cmd <= MAX_NON_PREFIXED_COMMAND {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1192);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.print_char(39);
self.help_ptr = 1;
self.help_line[0] = 1193;
if self.etex_mode == 1 {
self.help_line[0] = 1194;
}
self.back_error();
break 'exit_on1;
}
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() > 2 {
if self.etex_mode == 1 {
self.show_cur_cmd_chr();
}
}
}
if a >= 8 {
j = PROTECTED_TOKEN;
a = a - 8;
} else {
j = 0;
}
if (self.cur_cmd != DEF) && (((a % 4) != 0) || (j != 0)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(694);
self.print_esc(1184);
self.print(1195);
self.print_esc(1185);
self.help_ptr = 1;
self.help_line[0] = 1196;
if self.etex_mode == 1 {
self.help_line[0] = 1197;
self.print(1195);
self.print_esc(1198);
}
self.print(1199);
self.print_cmd_chr(self.cur_cmd, self.cur_chr);
self.print_char(39);
self.error();
}
if self.eqtb[(INT_BASE + GLOBAL_DEFS_CODE - ACTIVE_BASE) as usize].int() != 0 {
if self.eqtb[(INT_BASE + GLOBAL_DEFS_CODE - ACTIVE_BASE) as usize].int() < 0 {
if a >= 4 {
a = a - 4;
}
} else {
if !(a >= 4) {
a = a + 4;
}
}
}
'done_on1: {
match self.cur_cmd {
87 => { // set_font
if a >= 4 {
self.geq_define(CUR_FONT_LOC, DATA, self.cur_chr);
} else {
self.eq_define(CUR_FONT_LOC, DATA, self.cur_chr);
}
}
97 => { // def
if ((self.cur_chr & 1 != 0) && (!(a >= 4))) && (self.eqtb[(INT_BASE + GLOBAL_DEFS_CODE - ACTIVE_BASE) as usize].int() >= 0) {
a = a + 4;
}
e = self.cur_chr >= 2;
self.get_r_token();
p = self.cur_cs;
q = self.scan_toks(true, e);
if j != 0 {
q = self.get_avail();
self.mem[q as usize].set_lh(j);
let t7 = q as usize;
let t8 = self.mem[self.def_ref as usize].rh();
self.mem[t7].set_rh(t8);
let t9 = self.def_ref as usize;
self.mem[t9].set_rh(q);
}
if a >= 4 {
self.geq_define(p, CALL + (a % 4), self.def_ref);
} else {
self.eq_define(p, CALL + (a % 4), self.def_ref);
}
}
94 => { // let
n = self.cur_chr;
self.get_r_token();
p = self.cur_cs;
if n == NORMAL {
loop {
self.get_token();
if self.cur_cmd != SPACER { break; } }
if self.cur_tok == (OTHER_TOKEN + 61) {
self.get_token();
if self.cur_cmd == SPACER {
self.get_token();
}
}
} else {
self.get_token();
q = self.cur_tok;
self.get_token();
self.back_input();
self.cur_tok = q;
self.back_input();
}
if self.cur_cmd >= CALL {
let t10 = self.cur_chr as usize;
let t11 = self.mem[self.cur_chr as usize].lh() + 1;
self.mem[t10].set_lh(t11);
} else {
if (self.cur_cmd == REGISTER) || (self.cur_cmd == TOKS_REGISTER) {
if (self.cur_chr < self.size.mem_bot) || (self.cur_chr > ((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1)) {
let t12 = (self.cur_chr + 1) as usize;
let t13 = self.mem[(self.cur_chr + 1) as usize].lh() + 1;
self.mem[t12].set_lh(t13);
}
}
}
if a >= 4 {
self.geq_define(p, self.cur_cmd, self.cur_chr);
} else {
self.eq_define(p, self.cur_cmd, self.cur_chr);
}
}
95 => { // shorthand_def
n = self.cur_chr;
self.get_r_token();
p = self.cur_cs;
if a >= 4 {
self.geq_define(p, RELAX, 256);
} else {
self.eq_define(p, RELAX, 256);
}
self.scan_optional_equals();
match n {
0 => { // char_def_code
self.scan_char_num();
if a >= 4 {
self.geq_define(p, CHAR_GIVEN, self.cur_val);
} else {
self.eq_define(p, CHAR_GIVEN, self.cur_val);
}
}
1 => { // math_char_def_code
self.scan_fifteen_bit_int();
if a >= 4 {
self.geq_define(p, MATH_GIVEN, self.cur_val);
} else {
self.eq_define(p, MATH_GIVEN, self.cur_val);
}
}
_ => {
self.scan_register_num();
if self.cur_val > 255 {
j = n - COUNT_DEF_CODE;
if j > MU_VAL {
j = TOK_VAL;
}
self.find_sa_element(j, self.cur_val, true);
let t14 = (self.cur_ptr + 1) as usize;
let t15 = self.mem[(self.cur_ptr + 1) as usize].lh() + 1;
self.mem[t14].set_lh(t15);
if j == TOK_VAL {
j = TOKS_REGISTER;
} else {
j = REGISTER;
}
if a >= 4 {
self.geq_define(p, j, self.cur_ptr);
} else {
self.eq_define(p, j, self.cur_ptr);
}
} else {
match n {
2 => { // count_def_code
if a >= 4 {
self.geq_define(p, ASSIGN_INT, COUNT_BASE + self.cur_val);
} else {
self.eq_define(p, ASSIGN_INT, COUNT_BASE + self.cur_val);
}
}
3 => { // dimen_def_code
if a >= 4 {
self.geq_define(p, ASSIGN_DIMEN, SCALED_BASE + self.cur_val);
} else {
self.eq_define(p, ASSIGN_DIMEN, SCALED_BASE + self.cur_val);
}
}
4 => { // skip_def_code
if a >= 4 {
self.geq_define(p, ASSIGN_GLUE, SKIP_BASE + self.cur_val);
} else {
self.eq_define(p, ASSIGN_GLUE, SKIP_BASE + self.cur_val);
}
}
5 => { // mu_skip_def_code
if a >= 4 {
self.geq_define(p, ASSIGN_MU_GLUE, MU_SKIP_BASE + self.cur_val);
} else {
self.eq_define(p, ASSIGN_MU_GLUE, MU_SKIP_BASE + self.cur_val);
}
}
6 => { // toks_def_code
if a >= 4 {
self.geq_define(p, ASSIGN_TOKS, TOKS_BASE + self.cur_val);
} else {
self.eq_define(p, ASSIGN_TOKS, TOKS_BASE + self.cur_val);
}
}
_ => {
}
}
}
}
}
}
96 => { // read_to_cs
j = self.cur_chr;
self.scan_int();
n = self.cur_val;
if !self.scan_keyword(853) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1085);
self.help_ptr = 2;
self.help_line[1] = 1216;
self.help_line[0] = 1217;
self.error();
}
self.get_r_token();
p = self.cur_cs;
self.read_toks(n, p, j);
if a >= 4 {
self.geq_define(p, CALL, self.cur_val);
} else {
self.eq_define(p, CALL, self.cur_val);
}
}
71 | 72 => { // toks_register, assign_toks
q = self.cur_cs;
e = false;
if self.cur_cmd == TOKS_REGISTER {
if self.cur_chr == self.size.mem_bot {
self.scan_register_num();
if self.cur_val > 255 {
self.find_sa_element(TOK_VAL, self.cur_val, true);
self.cur_chr = self.cur_ptr;
e = true;
} else {
self.cur_chr = TOKS_BASE + self.cur_val;
}
} else {
e = true;
}
}
p = self.cur_chr;
self.scan_optional_equals();
loop {
self.get_x_token();
if (self.cur_cmd != SPACER) && (self.cur_cmd != RELAX) { break; } }
if self.cur_cmd != LEFT_BRACE {
if (self.cur_cmd == TOKS_REGISTER) || (self.cur_cmd == ASSIGN_TOKS) {
if self.cur_cmd == TOKS_REGISTER {
if self.cur_chr == self.size.mem_bot {
self.scan_register_num();
if self.cur_val < 256 {
q = self.eqtb[(TOKS_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(TOK_VAL, self.cur_val, false);
if self.cur_ptr == 0 {
q = 0;
} else {
q = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
} else {
q = self.mem[(self.cur_chr + 1) as usize].rh();
}
} else {
q = self.eqtb[(self.cur_chr - ACTIVE_BASE) as usize].rh();
}
if q == 0 {
if e {
if a >= 4 {
self.gsa_def(p, 0);
} else {
self.sa_def(p, 0);
}
} else {
if a >= 4 {
self.geq_define(p, UNDEFINED_CS, 0);
} else {
self.eq_define(p, UNDEFINED_CS, 0);
}
}
} else {
let t18 = q as usize;
let t19 = self.mem[q as usize].lh() + 1;
self.mem[t18].set_lh(t19);
if e {
if a >= 4 {
self.gsa_def(p, q);
} else {
self.sa_def(p, q);
}
} else {
if a >= 4 {
self.geq_define(p, CALL, q);
} else {
self.eq_define(p, CALL, q);
}
}
}
break 'done_on1;
}
}
self.back_input();
self.cur_cs = q;
q = self.scan_toks(false, false);
if self.mem[self.def_ref as usize].rh() == 0 {
if e {
if a >= 4 {
self.gsa_def(p, 0);
} else {
self.sa_def(p, 0);
}
} else {
if a >= 4 {
self.geq_define(p, UNDEFINED_CS, 0);
} else {
self.eq_define(p, UNDEFINED_CS, 0);
}
}
let t20 = self.def_ref as usize;
let t21 = self.avail;
self.mem[t20].set_rh(t21);
self.avail = self.def_ref;
self.dyn_used = self.dyn_used - 1;
} else {
if (p == OUTPUT_ROUTINE_LOC) && (!e) {
let t22 = self.get_avail();
let t23 = q as usize;
self.mem[t23].set_rh(t22);
q = self.mem[q as usize].rh();
self.mem[q as usize].set_lh(RIGHT_BRACE_TOKEN + 125);
q = self.get_avail();
self.mem[q as usize].set_lh(LEFT_BRACE_TOKEN + 123);
let t26 = q as usize;
let t27 = self.mem[self.def_ref as usize].rh();
self.mem[t26].set_rh(t27);
let t28 = self.def_ref as usize;
self.mem[t28].set_rh(q);
}
if e {
if a >= 4 {
self.gsa_def(p, self.def_ref);
} else {
self.sa_def(p, self.def_ref);
}
} else {
if a >= 4 {
self.geq_define(p, CALL, self.def_ref);
} else {
self.eq_define(p, CALL, self.def_ref);
}
}
}
}
73 => { // assign_int
p = self.cur_chr;
self.scan_optional_equals();
self.scan_int();
if a >= 4 {
self.geq_word_define(p, self.cur_val);
} else {
self.eq_word_define(p, self.cur_val);
}
}
74 => { // assign_dimen
p = self.cur_chr;
self.scan_optional_equals();
self.scan_dimen(false, false, false);
if a >= 4 {
self.geq_word_define(p, self.cur_val);
} else {
self.eq_word_define(p, self.cur_val);
}
}
75 | 76 => { // assign_glue, assign_mu_glue
p = self.cur_chr;
n = self.cur_cmd;
self.scan_optional_equals();
if n == ASSIGN_MU_GLUE {
self.scan_glue(MU_VAL);
} else {
self.scan_glue(GLUE_VAL);
}
self.trap_zero_glue();
if a >= 4 {
self.geq_define(p, GLUE_REF, self.cur_val);
} else {
self.eq_define(p, GLUE_REF, self.cur_val);
}
}
85 => { // def_code
if self.cur_chr == CAT_CODE_BASE {
n = MAX_CHAR_CODE;
} else {
if self.cur_chr == MATH_CODE_BASE {
n = 32768;
} else {
if self.cur_chr == SF_CODE_BASE {
n = 32767;
} else {
if self.cur_chr == DEL_CODE_BASE {
n = 16777215;
} else {
n = 255;
}
}
}
}
p = self.cur_chr;
self.scan_char_num();
p = p + self.cur_val;
self.scan_optional_equals();
self.scan_int();
if ((self.cur_val < 0) && (p < DEL_CODE_BASE)) || (self.cur_val > n) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1218);
self.print_int(self.cur_val);
if p < DEL_CODE_BASE {
self.print(1219);
} else {
self.print(1220);
}
self.print_int(n);
self.help_ptr = 1;
self.help_line[0] = 1221;
self.error();
self.cur_val = 0;
}
if p < MATH_CODE_BASE {
if a >= 4 {
self.geq_define(p, DATA, self.cur_val);
} else {
self.eq_define(p, DATA, self.cur_val);
}
} else {
if p < DEL_CODE_BASE {
if a >= 4 {
self.geq_define(p, DATA, self.cur_val + 0);
} else {
self.eq_define(p, DATA, self.cur_val + 0);
}
} else {
if a >= 4 {
self.geq_word_define(p, self.cur_val);
} else {
self.eq_word_define(p, self.cur_val);
}
}
}
}
86 => { // def_family
p = self.cur_chr;
self.scan_four_bit_int();
p = p + self.cur_val;
self.scan_optional_equals();
self.scan_font_ident();
if a >= 4 {
self.geq_define(p, DATA, self.cur_val);
} else {
self.eq_define(p, DATA, self.cur_val);
}
}
89 | 90 | 91 | 92 => { // register, advance, multiply, divide
self.do_register_command(a);
}
98 => { // set_box
self.scan_register_num();
if a >= 4 {
n = 1073774592 + self.cur_val;
} else {
n = 1073741824 + self.cur_val;
}
self.scan_optional_equals();
if self.set_box_allowed {
self.scan_box(n);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(689);
self.print_esc(540);
self.help_ptr = 2;
self.help_line[1] = 1227;
self.help_line[0] = 1228;
self.error();
}
}
79 => { // set_aux
self.alter_aux();
}
80 => { // set_prev_graf
self.alter_prev_graf();
}
81 => { // set_page_dimen
self.alter_page_so_far();
}
82 => { // set_page_int
self.alter_integer();
}
83 => { // set_box_dimen
self.alter_box_dimen();
}
84 => { // set_shape
q = self.cur_chr;
self.scan_optional_equals();
self.scan_int();
n = self.cur_val;
if n <= 0 {
p = 0;
} else {
if q > PAR_SHAPE_LOC {
n = (self.cur_val / 2) + 1;
p = self.get_node((2 * n) + 1);
self.mem[p as usize].set_lh(n);
n = self.cur_val;
self.mem[(p + 1) as usize].set_int(n);
for t34 in p + 2..=(p + n) + 1 { j = t34;
self.scan_int();
let t35 = j as usize;
let t36 = self.cur_val;
self.mem[t35].set_int(t36);
}
if !(n & 1 != 0) {
self.mem[((p + n) + 2) as usize].set_int(0);
}
} else {
p = self.get_node((2 * n) + 1);
self.mem[p as usize].set_lh(n);
for t39 in 1..=n { j = t39;
self.scan_dimen(false, false, false);
let t40 = ((p + (2 * j)) - 1) as usize;
let t41 = self.cur_val;
self.mem[t40].set_int(t41);
self.scan_dimen(false, false, false);
let t42 = (p + (2 * j)) as usize;
let t43 = self.cur_val;
self.mem[t42].set_int(t43);
}
}
}
if a >= 4 {
self.geq_define(q, SHAPE_REF, p);
} else {
self.eq_define(q, SHAPE_REF, p);
}
}
99 => { // hyph_data
if self.cur_chr == 1 {
self.new_patterns();
break 'done_on1;
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1232);
self.help_ptr = 0;
self.error();
loop {
self.get_token();
if self.cur_cmd == RIGHT_BRACE { break; } }
break 'exit_on1;
} else {
self.new_hyph_exceptions();
break 'done_on1;
}
}
77 => { // assign_font_dimen
self.find_font_dimen(true);
k = self.cur_val;
self.scan_optional_equals();
self.scan_dimen(false, false, false);
let t44 = k as usize;
let t45 = self.cur_val;
self.font_info[t44].set_int(t45);
}
78 => { // assign_font_int
if self.cur_chr >= LTX_BASE {
self.ltx_set_font_int(self.cur_chr);
} else {
n = self.cur_chr;
self.scan_font_ident();
f = self.cur_val;
self.scan_optional_equals();
self.scan_int();
if n == 0 {
let t46 = (f - FONT_BASE) as usize;
let t47 = self.cur_val;
self.hyphen_char[t46] = t47;
} else {
let t48 = (f - FONT_BASE) as usize;
let t49 = self.cur_val;
self.skew_char[t48] = t49;
}
}
}
88 => { // def_font
self.new_font(a);
}
100 => { // set_interaction
self.new_interaction();
}
_ => {
self.confusion(1191);
}
}
}
if self.after_token != 0 {
self.cur_tok = self.after_token;
self.back_input();
self.after_token = 0;
}
}
}

pub fn open_or_close_in(&mut self) {
let mut c: i32 = Default::default();
let mut n: i32 = Default::default();
c = self.cur_chr;
self.scan_four_bit_int();
n = self.cur_val;
if self.read_open[n as usize] != CLOSED {
self.a_close(Stream::ReadFile(n));
self.read_open[n as usize] = CLOSED;
}
if c != 0 {
self.scan_optional_equals();
self.scan_file_name();
if self.cur_ext == 339 {
self.cur_ext = 802;
}
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
if self.a_open_in(Stream::ReadFile(n)) {
self.read_open[n as usize] = JUST_OPEN;
}
}
}

pub fn issue_message(&mut self) {
let mut old_setting: i32 = Default::default();
let mut c: i32 = Default::default();
let mut s: i32 = Default::default();
c = self.cur_chr;
let t1 = self.scan_toks(false, true);
let t2 = (self.size.mem_top - 12) as usize;
self.mem[t2].set_rh(t1);
old_setting = self.selector;
self.selector = NEW_STRING;
self.token_show(self.def_ref);
self.selector = old_setting;
self.flush_list(self.def_ref);
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
s = self.make_string();
if c == 0 {
if (self.term_offset + (self.str_start[(s + 1) as usize] - self.str_start[s as usize])) > (self.size.max_print_line - 2) {
self.print_ln();
} else {
if (self.term_offset > 0) || (self.file_offset > 0) {
self.print_char(32);
}
}
self.slow_print(s);
self.flush_terminal();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(339);
self.slow_print(s);
if self.eqtb[(ERR_HELP_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.use_err_help = true;
} else {
if self.long_help_seen {
self.help_ptr = 1;
self.help_line[0] = 1248;
} else {
if self.interaction < ERROR_STOP_MODE {
self.long_help_seen = true;
}
self.help_ptr = 4;
self.help_line[3] = 1249;
self.help_line[2] = 1250;
self.help_line[1] = 1251;
self.help_line[0] = 1252;
}
}
self.error();
self.use_err_help = false;
}
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
}

pub fn shift_case(&mut self) {
let mut b: i32 = Default::default();
let mut p: i32 = Default::default();
let mut t: i32 = Default::default();
let mut c: i32 = Default::default();
b = self.cur_chr;
p = self.scan_toks(false, false);
p = self.mem[self.def_ref as usize].rh();
while p != 0 {
t = self.mem[p as usize].lh();
if t < (4095 + SINGLE_BASE) {
c = t % 256;
if self.eqtb[(b + c - ACTIVE_BASE) as usize].rh() != 0 {
let t1 = p as usize;
let t2 = (t - c) + self.eqtb[(b + c - ACTIVE_BASE) as usize].rh();
self.mem[t1].set_lh(t2);
}
}
p = self.mem[p as usize].rh();
}
self.begin_token_list(self.mem[self.def_ref as usize].rh(), BACKED_UP);
let t3 = self.def_ref as usize;
let t4 = self.avail;
self.mem[t3].set_rh(t4);
self.avail = self.def_ref;
self.dyn_used = self.dyn_used - 1;
}

pub fn show_whatever(&mut self) {
let mut p: i32 = Default::default();
let mut t: i32 = Default::default();
let mut m: i32 = Default::default();
let mut l: i32 = Default::default();
let mut n: i32 = Default::default();
'common_ending_on1: {
match self.cur_chr {
3 => { // show_lists_code
self.begin_diagnostic();
self.show_activities();
}
1 => { // show_box_code
self.scan_register_num();
if self.cur_val < 256 {
p = self.eqtb[(BOX_BASE + self.cur_val - ACTIVE_BASE) as usize].rh();
} else {
self.find_sa_element(4, self.cur_val, false);
if self.cur_ptr == 0 {
p = 0;
} else {
p = self.mem[(self.cur_ptr + 1) as usize].rh();
}
}
self.begin_diagnostic();
self.print_nl(1268);
self.print_int(self.cur_val);
self.print_char(61);
if p == 0 {
self.print(415);
} else {
self.show_box(p);
}
}
0 => { // show_code
self.get_token();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(1264);
if self.cur_cs != 0 {
self.sprint_cs(self.cur_cs);
self.print_char(61);
}
self.print_meaning();
break 'common_ending_on1;
}
4 => { // show_groups
self.begin_diagnostic();
self.show_save_groups();
}
6 => { // show_ifs
self.begin_diagnostic();
self.print_nl(339);
self.print_ln();
if self.cond_ptr == 0 {
self.print_nl(368);
self.print(1354);
} else {
p = self.cond_ptr;
n = 0;
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if p == 0 { break; } }
p = self.cond_ptr;
t = self.cur_if;
l = self.if_line;
m = self.if_limit;
loop {
self.print_nl(1355);
self.print_int(n);
self.print(575);
self.print_cmd_chr(IF_TEST, t);
if m == FI_CODE {
self.print_esc(787);
}
if l != 0 {
self.print(1353);
self.print_int(l);
}
n = n - 1;
t = self.mem[p as usize].b1();
l = self.mem[(p + 1) as usize].int();
m = self.mem[p as usize].b0();
p = self.mem[p as usize].rh();
if p == 0 { break; } }
}
}
_ => {
p = self.the_toks();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(1264);
self.token_show(self.size.mem_top - 3);
self.flush_list(self.mem[(self.size.mem_top - 3) as usize].rh());
break 'common_ending_on1;
}
}
self.end_diagnostic(true);
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1269);
if self.selector == TERM_AND_LOG {
if self.eqtb[(INT_BASE + TRACING_ONLINE_CODE - ACTIVE_BASE) as usize].int() <= 0 {
self.selector = TERM_ONLY;
self.print(1270);
self.selector = TERM_AND_LOG;
}
}
}
if self.interaction < ERROR_STOP_MODE {
self.help_ptr = 0;
self.error_count = self.error_count - 1;
} else {
if self.eqtb[(INT_BASE + TRACING_ONLINE_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.help_ptr = 3;
self.help_line[2] = 1259;
self.help_line[1] = 1260;
self.help_line[0] = 1261;
} else {
self.help_ptr = 5;
self.help_line[4] = 1259;
self.help_line[3] = 1260;
self.help_line[2] = 1261;
self.help_line[1] = 1262;
self.help_line[0] = 1263;
}
}
self.error();
}

pub fn store_fmt_file(&mut self) {
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut x: i32 = Default::default();
let mut w: Word = Default::default();
if self.save_ptr != 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1272);
self.help_ptr = 1;
self.help_line[0] = 1273;
if self.interaction == ERROR_STOP_MODE {
self.interaction = SCROLL_MODE;
}
if self.log_opened {
self.error();
}
self.history = FATAL_ERROR_STOP;
self.jump_out();
}
self.selector = NEW_STRING;
self.print(1286);
self.print(self.job_name);
self.print_char(32);
self.print_int(self.eqtb[(INT_BASE + YEAR_CODE - ACTIVE_BASE) as usize].int());
self.print_char(46);
self.print_int(self.eqtb[(INT_BASE + MONTH_CODE - ACTIVE_BASE) as usize].int());
self.print_char(46);
self.print_int(self.eqtb[(INT_BASE + DAY_CODE - ACTIVE_BASE) as usize].int());
self.print_char(41);
if self.interaction == BATCH_MODE {
self.selector = LOG_ONLY;
} else {
self.selector = TERM_AND_LOG;
}
if (self.pool_ptr + 1) > self.size.pool_size {
self.overflow(258, self.size.pool_size - self.init_pool_ptr);
}
self.format_ident = self.make_string();
self.pack_job_name(FORMAT_EXTENSION);
while !self.w_open_out(Stream::FmtFile) {
self.prompt_file_name(1287, FORMAT_EXTENSION);
}
self.print_nl(1288);
{ let t2 = self.w_make_name_string(Stream::FmtFile); self.slow_print(t2) };
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
self.print_nl(339);
self.slow_print(self.format_ident);
self.host.fmt_file.word().set_int(0);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.etex_mode);
self.host.fmt_file.put();
for t3 in 0..=ETEX_STATES - 1 { j = t3;
self.eqtb[(ETEX_STATE_BASE + j - ACTIVE_BASE) as usize].set_int(0);
}
while self.pseudo_files != 0 {
self.pseudo_close();
}
self.host.fmt_file.word().set_int(self.size.mem_bot);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.size.mem_top);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(EQTB_SIZE);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(HASH_PRIME);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(HYPH_SIZE);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.pool_ptr);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.str_ptr);
self.host.fmt_file.put();
for t5 in 0..=self.str_ptr { k = t5;
self.host.fmt_file.word().set_int(self.str_start[k as usize]);
self.host.fmt_file.put();
}
k = 0;
while (k + 4) < self.pool_ptr {
w.set_b0(i32::from(self.str_pool[k as usize]) + MIN_QUARTERWORD);
w.set_b1(i32::from(self.str_pool[(k + 1) as usize]) + MIN_QUARTERWORD);
w.set_b2(i32::from(self.str_pool[(k + 2) as usize]) + MIN_QUARTERWORD);
w.set_b3(i32::from(self.str_pool[(k + 3) as usize]) + MIN_QUARTERWORD);
*self.host.fmt_file.word() = w;
self.host.fmt_file.put();
k = k + 4;
}
k = self.pool_ptr - 4;
w.set_b0(i32::from(self.str_pool[k as usize]) + MIN_QUARTERWORD);
w.set_b1(i32::from(self.str_pool[(k + 1) as usize]) + MIN_QUARTERWORD);
w.set_b2(i32::from(self.str_pool[(k + 2) as usize]) + MIN_QUARTERWORD);
w.set_b3(i32::from(self.str_pool[(k + 3) as usize]) + MIN_QUARTERWORD);
*self.host.fmt_file.word() = w;
self.host.fmt_file.put();
self.print_ln();
self.print_int(self.str_ptr);
self.print(1274);
self.print_int(self.pool_ptr);
self.sort_avail();
self.var_used = 0;
self.host.fmt_file.word().set_int(self.lo_mem_max);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.rover);
self.host.fmt_file.put();
if self.etex_mode == 1 {
for t6 in INT_VAL..=TOK_VAL { k = t6;
self.host.fmt_file.word().set_int(self.sa_root[(k - INT_VAL) as usize]);
self.host.fmt_file.put();
}
}
p = self.size.mem_bot;
q = self.rover;
x = 0;
loop {
for t7 in p..=q + 1 { k = t7;
self.host.fmt_file.set(self.mem[k as usize]);
self.host.fmt_file.put();
}
x = ((x + q) + 2) - p;
self.var_used = (self.var_used + q) - p;
p = q + self.mem[q as usize].lh();
q = self.mem[(q + 1) as usize].rh();
if q == self.rover { break; } }
self.var_used = (self.var_used + self.lo_mem_max) - p;
self.dyn_used = (self.mem_end + 1) - self.hi_mem_min;
for t8 in p..=self.lo_mem_max { k = t8;
self.host.fmt_file.set(self.mem[k as usize]);
self.host.fmt_file.put();
}
x = ((x + self.lo_mem_max) + 1) - p;
self.host.fmt_file.word().set_int(self.hi_mem_min);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.avail);
self.host.fmt_file.put();
for t9 in self.hi_mem_min..=self.mem_end { k = t9;
self.host.fmt_file.set(self.mem[k as usize]);
self.host.fmt_file.put();
}
x = ((x + self.mem_end) + 1) - self.hi_mem_min;
p = self.avail;
while p != 0 {
self.dyn_used = self.dyn_used - 1;
p = self.mem[p as usize].rh();
}
self.host.fmt_file.word().set_int(self.var_used);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.dyn_used);
self.host.fmt_file.put();
self.print_ln();
self.print_int(x);
self.print(1275);
self.print_int(self.var_used);
self.print_char(38);
self.print_int(self.dyn_used);
k = ACTIVE_BASE;
loop {
j = k;
'done1_on10: {
'found1_on10: {
while j < (INT_BASE - 1) {
if ((self.eqtb[(j - ACTIVE_BASE) as usize].rh() == self.eqtb[(j + 1 - ACTIVE_BASE) as usize].rh()) && (self.eqtb[(j - ACTIVE_BASE) as usize].b0() == self.eqtb[(j + 1 - ACTIVE_BASE) as usize].b0())) && (self.eqtb[(j - ACTIVE_BASE) as usize].b1() == self.eqtb[(j + 1 - ACTIVE_BASE) as usize].b1()) {
break 'found1_on10;
}
j = j + 1;
}
l = INT_BASE;
break 'done1_on10;
}
j = j + 1;
l = j;
while j < (INT_BASE - 1) {
if ((self.eqtb[(j - ACTIVE_BASE) as usize].rh() != self.eqtb[(j + 1 - ACTIVE_BASE) as usize].rh()) || (self.eqtb[(j - ACTIVE_BASE) as usize].b0() != self.eqtb[(j + 1 - ACTIVE_BASE) as usize].b0())) || (self.eqtb[(j - ACTIVE_BASE) as usize].b1() != self.eqtb[(j + 1 - ACTIVE_BASE) as usize].b1()) {
break 'done1_on10;
}
j = j + 1;
}
}
self.host.fmt_file.word().set_int(l - k);
self.host.fmt_file.put();
while k < l {
self.host.fmt_file.set(self.eqtb[(k - ACTIVE_BASE) as usize]);
self.host.fmt_file.put();
k = k + 1;
}
k = j + 1;
self.host.fmt_file.word().set_int(k - l);
self.host.fmt_file.put();
if k == INT_BASE { break; } }
loop {
j = k;
'done2_on11: {
'found2_on11: {
while j < EQTB_SIZE {
if self.eqtb[(j - ACTIVE_BASE) as usize].int() == self.eqtb[(j + 1 - ACTIVE_BASE) as usize].int() {
break 'found2_on11;
}
j = j + 1;
}
l = EQTB_SIZE + 1;
break 'done2_on11;
}
j = j + 1;
l = j;
while j < EQTB_SIZE {
if self.eqtb[(j - ACTIVE_BASE) as usize].int() != self.eqtb[(j + 1 - ACTIVE_BASE) as usize].int() {
break 'done2_on11;
}
j = j + 1;
}
}
self.host.fmt_file.word().set_int(l - k);
self.host.fmt_file.put();
while k < l {
self.host.fmt_file.set(self.eqtb[(k - ACTIVE_BASE) as usize]);
self.host.fmt_file.put();
k = k + 1;
}
k = j + 1;
self.host.fmt_file.word().set_int(k - l);
self.host.fmt_file.put();
if k > EQTB_SIZE { break; } }
self.host.fmt_file.word().set_int(self.par_loc);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.write_loc);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hash_used);
self.host.fmt_file.put();
self.cs_count = (FROZEN_CONTROL_SEQUENCE - 1) - self.hash_used;
for t12 in HASH_BASE..=self.hash_used { p = t12;
if self.hash[(p - HASH_BASE) as usize].rh() != 0 {
self.host.fmt_file.word().set_int(p);
self.host.fmt_file.put();
*self.host.fmt_file.word() = self.hash[(p - HASH_BASE) as usize];
self.host.fmt_file.put();
self.cs_count = self.cs_count + 1;
}
}
for t13 in self.hash_used + 1..=UNDEFINED_CONTROL_SEQUENCE - 1 { p = t13;
*self.host.fmt_file.word() = self.hash[(p - HASH_BASE) as usize];
self.host.fmt_file.put();
}
self.host.fmt_file.word().set_int(self.cs_count);
self.host.fmt_file.put();
self.print_ln();
self.print_int(self.cs_count);
self.print(1276);
self.host.fmt_file.word().set_int(self.fmem_ptr);
self.host.fmt_file.put();
for t14 in 0..=self.fmem_ptr - 1 { k = t14;
self.host.fmt_file.set(self.font_info[k as usize]);
self.host.fmt_file.put();
}
self.host.fmt_file.word().set_int(self.font_ptr);
self.host.fmt_file.put();
for t15 in FONT_BASE..=self.font_ptr { k = t15;
*self.host.fmt_file.word() = self.font_check[(k - FONT_BASE) as usize];
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_size[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_dsize[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_params[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hyphen_char[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.skew_char[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_name[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_area[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(i32::from(self.font_bc[(k - FONT_BASE) as usize]));
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(i32::from(self.font_ec[(k - FONT_BASE) as usize]));
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.char_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.width_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.height_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.depth_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.italic_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.lig_kern_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.kern_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.exten_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.param_base[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_glue[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.bchar_label[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_bchar[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.font_false_bchar[(k - FONT_BASE) as usize]);
self.host.fmt_file.put();
self.print_nl(1279);
self.print_esc(self.hash[(FONT_ID_BASE + k - HASH_BASE) as usize].rh());
self.print_char(61);
self.print_file_name(self.font_name[(k - FONT_BASE) as usize], self.font_area[(k - FONT_BASE) as usize], 339);
if self.font_size[(k - FONT_BASE) as usize] != self.font_dsize[(k - FONT_BASE) as usize] {
self.print(751);
self.print_scaled(self.font_size[(k - FONT_BASE) as usize]);
self.print(402);
}
}
self.print_ln();
self.print_int(self.fmem_ptr - 7);
self.print(1277);
self.print_int(self.font_ptr - FONT_BASE);
self.print(1278);
if self.font_ptr != (FONT_BASE + 1) {
self.print_char(115);
}
self.host.fmt_file.word().set_int(self.hyph_count);
self.host.fmt_file.put();
for t16 in 0..=HYPH_SIZE { k = t16;
if self.hyph_word[k as usize] != 0 {
self.host.fmt_file.word().set_int(k);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hyph_word[k as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hyph_list[k as usize]);
self.host.fmt_file.put();
}
}
self.print_ln();
self.print_int(self.hyph_count);
self.print(1280);
if self.hyph_count != 1 {
self.print_char(115);
}
if self.trie_not_ready {
self.init_trie();
}
self.host.fmt_file.word().set_int(self.trie_max);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hyph_start);
self.host.fmt_file.put();
for t17 in 0..=self.trie_max { k = t17;
*self.host.fmt_file.word() = self.trie[k as usize];
self.host.fmt_file.put();
}
self.host.fmt_file.word().set_int(self.trie_op_ptr);
self.host.fmt_file.put();
for t18 in 1..=self.trie_op_ptr { k = t18;
self.host.fmt_file.word().set_int(self.hyf_distance[(k - 1) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hyf_num[(k - 1) as usize]);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.hyf_next[(k - 1) as usize]);
self.host.fmt_file.put();
}
self.print_nl(1281);
self.print_int(self.trie_max);
self.print(1282);
self.print_int(self.trie_op_ptr);
self.print(1283);
if self.trie_op_ptr != 1 {
self.print_char(115);
}
self.print(1284);
self.print_int(self.size.trie_op_size);
for t19 in (0..=255).rev() { k = t19;
if self.trie_used[k as usize] > MIN_QUARTERWORD {
self.print_nl(811);
self.print_int(self.trie_used[k as usize] - MIN_QUARTERWORD);
self.print(1285);
self.print_int(k);
self.host.fmt_file.word().set_int(k);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.trie_used[k as usize] - MIN_QUARTERWORD);
self.host.fmt_file.put();
}
}
self.host.fmt_file.word().set_int(self.interaction);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(self.format_ident);
self.host.fmt_file.put();
self.host.fmt_file.word().set_int(69069);
self.host.fmt_file.put();
self.eqtb[(INT_BASE + TRACING_STATS_CODE - ACTIVE_BASE) as usize].set_int(0);
self.w_close(Stream::FmtFile);
}

pub fn new_whatsit(&mut self, mut s: i32, mut w: i32) {
let mut p: i32 = Default::default();
p = self.get_node(w);
self.mem[p as usize].set_b0(WHATSIT_NODE);
self.mem[p as usize].set_b1(s);
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(p);
self.cur_list.tail_field = p;
}

pub fn new_write_whatsit(&mut self, mut w: i32) {
self.new_whatsit(self.cur_chr, w);
if w != WRITE_NODE_SIZE {
self.scan_four_bit_int();
} else {
self.scan_int();
if self.cur_val < 0 {
self.cur_val = 17;
} else {
if self.cur_val > 15 {
self.cur_val = 16;
}
}
}
let t1 = (self.cur_list.tail_field + 1) as usize;
let t2 = self.cur_val;
self.mem[t1].set_lh(t2);
}

pub fn do_extension(&mut self) {
let mut i: i32 = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
match self.cur_chr {
0 => { // open_node
self.new_write_whatsit(OPEN_NODE_SIZE);
self.scan_optional_equals();
self.scan_file_name();
let t1 = (self.cur_list.tail_field + 1) as usize;
let t2 = self.cur_name;
self.mem[t1].set_rh(t2);
let t3 = (self.cur_list.tail_field + 2) as usize;
let t4 = self.cur_area;
self.mem[t3].set_lh(t4);
let t5 = (self.cur_list.tail_field + 2) as usize;
let t6 = self.cur_ext;
self.mem[t5].set_rh(t6);
}
1 => { // write_node
k = self.cur_cs;
self.new_write_whatsit(WRITE_NODE_SIZE);
self.cur_cs = k;
p = self.scan_toks(false, false);
let t7 = (self.cur_list.tail_field + 1) as usize;
let t8 = self.def_ref;
self.mem[t7].set_rh(t8);
}
2 => { // close_node
self.new_write_whatsit(WRITE_NODE_SIZE);
let t9 = (self.cur_list.tail_field + 1) as usize;
self.mem[t9].set_rh(0);
}
3 => { // special_node
self.new_whatsit(SPECIAL_NODE, WRITE_NODE_SIZE);
let t10 = (self.cur_list.tail_field + 1) as usize;
self.mem[t10].set_lh(0);
p = self.scan_toks(false, true);
let t11 = (self.cur_list.tail_field + 1) as usize;
let t12 = self.def_ref;
self.mem[t11].set_rh(t12);
}
4 => { // immediate_code
self.get_x_token();
if (self.cur_cmd == EXTENSION) && (self.cur_chr >= LTX_BASE) {
self.ltx_immediate();
} else {
if (self.cur_cmd == EXTENSION) && (self.cur_chr <= CLOSE_NODE) {
p = self.cur_list.tail_field;
self.do_extension();
self.out_what(self.cur_list.tail_field);
self.flush_node_list(self.cur_list.tail_field);
self.cur_list.tail_field = p;
self.mem[p as usize].set_rh(0);
} else {
self.back_input();
}
}
}
5 => { // set_language_code
if self.cur_list.mode_field.abs() != HMODE {
self.report_illegal_case();
} else {
self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE);
self.scan_int();
if self.cur_val <= 0 {
self.cur_list.aux_field.set_rh(0);
} else {
if self.cur_val > 255 {
self.cur_list.aux_field.set_rh(0);
} else {
self.cur_list.aux_field.set_rh(self.cur_val);
}
}
let t14 = (self.cur_list.tail_field + 1) as usize;
let t15 = self.cur_list.aux_field.rh();
self.mem[t14].set_rh(t15);
let t16 = self.norm_min(self.eqtb[(INT_BASE + LEFT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int());
let t17 = (self.cur_list.tail_field + 1) as usize;
self.mem[t17].set_b0(t16);
let t18 = self.norm_min(self.eqtb[(INT_BASE + RIGHT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int());
let t19 = (self.cur_list.tail_field + 1) as usize;
self.mem[t19].set_b1(t18);
}
}
_ => {
self.ltx_extension(self.cur_chr);
}
}
}

pub fn fix_language(&mut self) {
let mut l: i32 = Default::default();
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() <= 0 {
l = 0;
} else {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() > 255 {
l = 0;
} else {
l = self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int();
}
}
if l != self.cur_list.aux_field.rh() {
self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE);
let t1 = (self.cur_list.tail_field + 1) as usize;
self.mem[t1].set_rh(l);
self.cur_list.aux_field.set_rh(l);
let t2 = self.norm_min(self.eqtb[(INT_BASE + LEFT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int());
let t3 = (self.cur_list.tail_field + 1) as usize;
self.mem[t3].set_b0(t2);
let t4 = self.norm_min(self.eqtb[(INT_BASE + RIGHT_HYPHEN_MIN_CODE - ACTIVE_BASE) as usize].int());
let t5 = (self.cur_list.tail_field + 1) as usize;
self.mem[t5].set_b1(t4);
}
}

pub fn handle_right_brace(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut d: i32 = Default::default();
let mut f: i32 = Default::default();
match self.cur_group {
1 => { // simple_group
self.unsave();
}
0 => { // bottom_level
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1055);
self.help_ptr = 2;
self.help_line[1] = 1056;
self.help_line[0] = 1057;
self.error();
}
14 | 15 | 16 => { // semi_simple_group, math_shift_group, math_left_group
self.extra_right_brace();
}
2 => { // hbox_group
self.package(0);
}
3 => { // adjusted_hbox_group
self.adjust_tail = self.size.mem_top - 5;
self.package(0);
}
4 => { // vbox_group
self.end_graf();
self.package(0);
}
5 => { // vtop_group
self.end_graf();
self.package(VTOP_CODE);
}
11 => { // insert_group
self.end_graf();
q = self.eqtb[(GLUE_BASE + SPLIT_TOP_SKIP_CODE - ACTIVE_BASE) as usize].rh();
let t3 = q as usize;
let t4 = self.mem[q as usize].rh() + 1;
self.mem[t3].set_rh(t4);
d = self.eqtb[(DIMEN_BASE + SPLIT_MAX_DEPTH_CODE - ACTIVE_BASE) as usize].int();
f = self.eqtb[(INT_BASE + FLOATING_PENALTY_CODE - ACTIVE_BASE) as usize].int();
self.unsave();
self.save_ptr = self.save_ptr - 1;
p = self.vpackage(self.mem[self.cur_list.head_field as usize].rh(), 0, ADDITIONAL, 1073741823);
self.pop_nest();
if self.save_stack[(self.save_ptr + 0) as usize].int() < 255 {
let t5 = self.get_node(INS_NODE_SIZE);
let t6 = self.cur_list.tail_field as usize;
self.mem[t6].set_rh(t5);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t7 = self.cur_list.tail_field as usize;
self.mem[t7].set_b0(INS_NODE);
let t8 = self.cur_list.tail_field as usize;
let t9 = self.save_stack[(self.save_ptr + 0) as usize].int() + MIN_QUARTERWORD;
self.mem[t8].set_b1(t9);
let t10 = (self.cur_list.tail_field + HEIGHT_OFFSET) as usize;
let t11 = self.mem[(p + HEIGHT_OFFSET) as usize].int() + self.mem[(p + DEPTH_OFFSET) as usize].int();
self.mem[t10].set_int(t11);
let t12 = (self.cur_list.tail_field + 4) as usize;
let t13 = self.mem[(p + LIST_OFFSET) as usize].rh();
self.mem[t12].set_lh(t13);
let t14 = (self.cur_list.tail_field + 4) as usize;
self.mem[t14].set_rh(q);
let t15 = (self.cur_list.tail_field + DEPTH_OFFSET) as usize;
self.mem[t15].set_int(d);
let t16 = (self.cur_list.tail_field + 1) as usize;
self.mem[t16].set_int(f);
} else {
let t17 = self.get_node(SMALL_NODE_SIZE);
let t18 = self.cur_list.tail_field as usize;
self.mem[t18].set_rh(t17);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t19 = self.cur_list.tail_field as usize;
self.mem[t19].set_b0(ADJUST_NODE);
let t20 = self.cur_list.tail_field as usize;
self.mem[t20].set_b1(0);
let t21 = (self.cur_list.tail_field + 1) as usize;
let t22 = self.mem[(p + LIST_OFFSET) as usize].rh();
self.mem[t21].set_int(t22);
self.delete_glue_ref(q);
}
self.free_node(p, BOX_NODE_SIZE);
if self.nest_ptr == 0 {
self.build_page();
}
}
8 => { // output_group
if (self.cur_input.loc_field != 0) || ((self.cur_input.index_field != OUTPUT_TEXT) && (self.cur_input.index_field != BACKED_UP)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1022);
self.help_ptr = 2;
self.help_line[1] = 1023;
self.help_line[0] = 1024;
self.error();
loop {
self.get_token();
if self.cur_input.loc_field == 0 { break; } }
}
self.end_token_list();
self.end_graf();
self.unsave();
self.output_active = false;
self.insert_penalties = 0;
if self.eqtb[(BOX_BASE + 255 - ACTIVE_BASE) as usize].rh() != 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(1025);
self.print_esc(414);
self.print_int(255);
self.help_ptr = 3;
self.help_line[2] = 1026;
self.help_line[1] = 1027;
self.help_line[0] = 1028;
self.box_error(255);
}
if self.cur_list.tail_field != self.cur_list.head_field {
let t28 = self.page_tail as usize;
let t29 = self.mem[self.cur_list.head_field as usize].rh();
self.mem[t28].set_rh(t29);
self.page_tail = self.cur_list.tail_field;
}
if self.mem[(self.size.mem_top - 2) as usize].rh() != 0 {
if self.mem[(self.size.mem_top - 1) as usize].rh() == 0 {
let t30 = 0;
let t31 = self.page_tail;
self.nest[t30].tail_field = t31;
}
let t32 = self.page_tail as usize;
let t33 = self.mem[(self.size.mem_top - 1) as usize].rh();
self.mem[t32].set_rh(t33);
let t34 = (self.size.mem_top - 1) as usize;
let t35 = self.mem[(self.size.mem_top - 2) as usize].rh();
self.mem[t34].set_rh(t35);
self.mem[(self.size.mem_top - 2) as usize].set_rh(0);
self.page_tail = self.size.mem_top - 2;
}
self.flush_node_list(self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize]);
self.disc_ptr[(LAST_BOX_CODE - COPY_CODE) as usize] = 0;
self.pop_nest();
self.build_page();
}
10 => { // disc_group
self.build_discretionary();
}
6 => { // align_group
self.back_input();
self.cur_tok = 4095 + FROZEN_CR;
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(263);
self.print(634);
self.print_esc(911);
self.print(635);
self.help_ptr = 1;
self.help_line[0] = 1137;
self.ins_error();
}
7 => { // no_align_group
self.end_graf();
self.unsave();
self.align_peek();
}
12 => { // vcenter_group
self.end_graf();
self.unsave();
self.save_ptr = self.save_ptr - 2;
p = self.vpackage(self.mem[self.cur_list.head_field as usize].rh(), self.save_stack[(self.save_ptr + 1) as usize].int(), self.save_stack[(self.save_ptr + 0) as usize].int(), 1073741823);
self.pop_nest();
let t39 = self.new_noad();
let t40 = self.cur_list.tail_field as usize;
self.mem[t40].set_rh(t39);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t41 = self.cur_list.tail_field as usize;
self.mem[t41].set_b0(VCENTER_NOAD);
let t42 = (self.cur_list.tail_field + 1) as usize;
self.mem[t42].set_rh(SUB_BOX);
let t43 = (self.cur_list.tail_field + 1) as usize;
self.mem[t43].set_lh(p);
}
13 => { // math_choice_group
self.build_choices();
}
9 => { // math_group
self.unsave();
self.save_ptr = self.save_ptr - 1;
let t44 = self.save_stack[(self.save_ptr + 0) as usize].int() as usize;
self.mem[t44].set_rh(SUB_MLIST);
p = self.fin_mlist(0);
let t45 = self.save_stack[(self.save_ptr + 0) as usize].int() as usize;
self.mem[t45].set_lh(p);
if p != 0 {
if self.mem[p as usize].rh() == 0 {
if self.mem[p as usize].b0() == ORD_NOAD {
if self.mem[(p + 3) as usize].rh() == EMPTY {
if self.mem[(p + 2) as usize].rh() == EMPTY {
let t46 = self.save_stack[(self.save_ptr + 0) as usize].int() as usize;
let t47 = self.mem[(p + 1) as usize];
self.mem[t46] = t47;
self.free_node(p, NOAD_SIZE);
}
}
} else {
if self.mem[p as usize].b0() == ACCENT_NOAD {
if self.save_stack[(self.save_ptr + 0) as usize].int() == (self.cur_list.tail_field + 1) {
if self.mem[self.cur_list.tail_field as usize].b0() == ORD_NOAD {
q = self.cur_list.head_field;
while self.mem[q as usize].rh() != self.cur_list.tail_field {
q = self.mem[q as usize].rh();
}
self.mem[q as usize].set_rh(p);
self.free_node(self.cur_list.tail_field, NOAD_SIZE);
self.cur_list.tail_field = p;
}
}
}
}
}
}
}
_ => {
self.confusion(1058);
}
}
}

pub fn main_control(&mut self) {
let mut t: i32 = Default::default();
let mut state1 = 0; 'go1: loop { match state1 {
0 => {
if (self.eqtb[(EVERY_JOB_LOC - ACTIVE_BASE) as usize].rh() != 0) && (!self.resuming) {
self.begin_token_list(self.eqtb[(EVERY_JOB_LOC - ACTIVE_BASE) as usize].rh(), EVERY_JOB_TEXT);
}
self.resuming = false;
state1 = 1; }
1 => {
self.at_rest = true;
self.get_x_token();
self.at_rest = false;
state1 = 2; }
2 => {
if self.interrupt != 0 {
if self.ok_to_interrupt {
self.back_input();
if self.interrupt != 0 {
self.pause_for_instructions();
}
{ state1 = 1; continue 'go1; };
}
}
if self.eqtb[(INT_BASE + TRACING_COMMANDS_CODE - ACTIVE_BASE) as usize].int() > 0 {
self.show_cur_cmd_chr();
}
match self.cur_list.mode_field.abs() + self.cur_cmd {
113 | 114 | 170 => { // hmode+letter, hmode+other_char, hmode+char_given
{ state1 = 3; continue 'go1; };
}
118 => { // hmode+char_num
self.scan_char_num();
self.cur_chr = self.cur_val;
{ state1 = 3; continue 'go1; };
}
167 => { // hmode+no_boundary
self.get_x_token();
if (((self.cur_cmd == LETTER) || (self.cur_cmd == OTHER_CHAR)) || (self.cur_cmd == CHAR_GIVEN)) || (self.cur_cmd == CHAR_NUM) {
self.cancel_boundary = true;
}
{ state1 = 2; continue 'go1; };
}
112 => { // hmode+spacer
if self.cur_list.aux_field.lh() == 1000 {
{ state1 = 14; continue 'go1; };
} else {
self.app_space();
}
}
166 | 267 => { // hmode+ex_space, mmode+ex_space
{ state1 = 14; continue 'go1; };
}
1 | 102 | 203 | 11 | 213 | 268 => { // vmode+relax, hmode+relax, mmode+relax, vmode+spacer, mmode+spacer, mmode+no_boundary
}
40 | 141 | 242 => { // vmode+ignore_spaces, hmode+ignore_spaces, mmode+ignore_spaces
loop {
self.get_x_token();
if self.cur_cmd != SPACER { break; } }
{ state1 = 2; continue 'go1; };
}
15 => { // vmode+stop
if self.its_all_over() {
{ state1 = 15; continue 'go1; };
}
}
23 | 123 | 224 | 71 | 172 | 273 | 39 | 45 | 49 | 150 | 7 | 108 | 209 => { // vmode+vmove, hmode+hmove, mmode+hmove, vmode+last_item, hmode+last_item, mmode+last_item, vmode+vadjust, vmode+ital_corr, vmode+eq_no, hmode+eq_no, vmode+mac_param, hmode+mac_param, mmode+mac_param
self.report_illegal_case();
}
8 | 109 | 9 | 110 | 18 | 119 | 70 | 171 | 51 | 152 | 16 | 117 | 50 | 151 | 53 | 154 | 67 | 168 | 54 | 155 | 55 | 156 | 57 | 158 | 56 | 157 | 31 | 132 | 52 | 153 | 29 | 130 | 47 | 148 | 212 | 216 | 217 | 230 | 227 | 236 | 239 => { // vmode+sup_mark, hmode+sup_mark, vmode+sub_mark, hmode+sub_mark, vmode+math_char_num, hmode+math_char_num, vmode+math_given, hmode+math_given, vmode+math_comp, hmode+math_comp, vmode+delim_num, hmode+delim_num, vmode+left_right, hmode+left_right, vmode+above, hmode+above, vmode+radical, hmode+radical, vmode+math_style, hmode+math_style, vmode+math_choice, hmode+math_choice, vmode+vcenter, hmode+vcenter, vmode+non_script, hmode+non_script, vmode+mkern, hmode+mkern, vmode+limit_switch, hmode+limit_switch, vmode+mskip, hmode+mskip, vmode+math_accent, hmode+math_accent, mmode+endv, mmode+par_end, mmode+stop, mmode+vskip, mmode+un_vbox, mmode+valign, mmode+hrule
self.insert_dollar_sign();
}
37 | 137 | 238 => { // vmode+hrule, hmode+vrule, mmode+vrule
let t2 = self.scan_rule_spec();
let t3 = self.cur_list.tail_field as usize;
self.mem[t3].set_rh(t2);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
if self.cur_list.mode_field.abs() == VMODE {
self.cur_list.aux_field.set_int(-65536000);
} else {
if self.cur_list.mode_field.abs() == HMODE {
self.cur_list.aux_field.set_lh(1000);
}
}
}
28 | 128 | 229 | 231 => { // vmode+vskip, hmode+hskip, mmode+hskip, mmode+mskip
self.append_glue();
}
30 | 131 | 232 | 233 => { // vmode+kern, hmode+kern, mmode+kern, mmode+mkern
self.append_kern();
}
2 | 103 => { // vmode+left_brace, hmode+left_brace
self.new_save_level(SIMPLE_GROUP);
}
62 | 163 | 264 => { // vmode+begin_group, hmode+begin_group, mmode+begin_group
self.new_save_level(SEMI_SIMPLE_GROUP);
}
63 | 164 | 265 => { // vmode+end_group, hmode+end_group, mmode+end_group
if self.cur_group == SEMI_SIMPLE_GROUP {
self.unsave();
} else {
self.off_save();
}
}
3 | 104 | 205 => { // vmode+right_brace, hmode+right_brace, mmode+right_brace
self.handle_right_brace();
}
22 | 124 | 225 => { // vmode+hmove, hmode+vmove, mmode+vmove
t = self.cur_chr;
self.scan_dimen(false, false, false);
if t == 0 {
self.scan_box(self.cur_val);
} else {
self.scan_box(-self.cur_val);
}
}
32 | 133 | 234 => { // vmode+leader_ship, hmode+leader_ship, mmode+leader_ship
self.scan_box((1073807361 - A_LEADERS) + self.cur_chr);
}
21 | 122 | 223 => { // vmode+make_box, hmode+make_box, mmode+make_box
self.begin_box(0);
}
44 => { // vmode+start_par
self.new_graf(self.cur_chr > 0);
}
12 | 13 | 17 | 69 | 4 | 24 | 36 | 46 | 48 | 27 | 34 | 65 | 66 => { // vmode+letter, vmode+other_char, vmode+char_num, vmode+char_given, vmode+math_shift, vmode+un_hbox, vmode+vrule, vmode+accent, vmode+discretionary, vmode+hskip, vmode+valign, vmode+ex_space, vmode+no_boundary
self.back_input();
self.new_graf(true);
}
145 | 246 => { // hmode+start_par, mmode+start_par
if self.cur_chr != 2 {
self.indent_in_hmode();
}
}
14 => { // vmode+par_end
self.normal_paragraph();
if self.cur_list.mode_field > 0 {
self.build_page();
}
}
115 => { // hmode+par_end
if self.align_state < 0 {
self.off_save();
}
self.end_graf();
if self.cur_list.mode_field == VMODE {
self.build_page();
}
}
116 | 129 | 138 | 126 | 134 => { // hmode+stop, hmode+vskip, hmode+hrule, hmode+un_vbox, hmode+halign
self.head_for_vmode();
}
38 | 139 | 240 | 140 | 241 => { // vmode+insert, hmode+insert, mmode+insert, hmode+vadjust, mmode+vadjust
self.begin_insert_or_adjust();
}
19 | 120 | 221 => { // vmode+mark, hmode+mark, mmode+mark
self.make_mark();
}
43 | 144 | 245 => { // vmode+break_penalty, hmode+break_penalty, mmode+break_penalty
self.append_penalty();
}
26 | 127 | 228 => { // vmode+remove_item, hmode+remove_item, mmode+remove_item
self.delete_last();
}
25 | 125 | 226 => { // vmode+un_vbox, hmode+un_hbox, mmode+un_hbox
self.unpackage();
}
146 => { // hmode+ital_corr
self.append_italic_correction();
}
247 => { // mmode+ital_corr
let t4 = self.new_kern(0);
let t5 = self.cur_list.tail_field as usize;
self.mem[t5].set_rh(t4);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
149 | 250 => { // hmode+discretionary, mmode+discretionary
self.append_discretionary();
}
147 => { // hmode+accent
self.make_accent();
}
6 | 107 | 208 | 5 | 106 | 207 => { // vmode+car_ret, hmode+car_ret, mmode+car_ret, vmode+tab_mark, hmode+tab_mark, mmode+tab_mark
self.align_error();
}
35 | 136 | 237 => { // vmode+no_align, hmode+no_align, mmode+no_align
self.no_align_error();
}
64 | 165 | 266 => { // vmode+omit, hmode+omit, mmode+omit
self.omit_error();
}
33 => { // vmode+halign
self.init_align();
}
135 => { // hmode+valign
if self.cur_chr > 0 {
if self.etex_enabled(self.eqtb[(ETEX_STATE_BASE + TEXXET_CODE - ACTIVE_BASE) as usize].int() > 0, self.cur_cmd, self.cur_chr) {
let t6 = self.new_math(0, self.cur_chr);
let t7 = self.cur_list.tail_field as usize;
self.mem[t7].set_rh(t6);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
} else {
self.init_align();
}
}
235 => { // mmode+halign
if self.privileged() {
if self.cur_group == MATH_SHIFT_GROUP {
self.init_align();
} else {
self.off_save();
}
}
}
10 | 111 => { // vmode+endv, hmode+endv
self.do_endv();
}
68 | 169 | 270 => { // vmode+end_cs_name, hmode+end_cs_name, mmode+end_cs_name
self.cs_error();
}
105 => { // hmode+math_shift
self.init_math();
}
251 => { // mmode+eq_no
if self.privileged() {
if self.cur_group == MATH_SHIFT_GROUP {
self.start_eq_no();
} else {
self.off_save();
}
}
}
204 => { // mmode+left_brace
let t8 = self.new_noad();
let t9 = self.cur_list.tail_field as usize;
self.mem[t9].set_rh(t8);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
self.back_input();
self.scan_math(self.cur_list.tail_field + 1);
}
214 | 215 | 271 => { // mmode+letter, mmode+other_char, mmode+char_given
self.set_math_char(self.eqtb[(MATH_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh() - 0);
}
219 => { // mmode+char_num
self.scan_char_num();
self.cur_chr = self.cur_val;
self.set_math_char(self.eqtb[(MATH_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh() - 0);
}
220 => { // mmode+math_char_num
self.scan_fifteen_bit_int();
self.set_math_char(self.cur_val);
}
272 => { // mmode+math_given
self.set_math_char(self.cur_chr);
}
218 => { // mmode+delim_num
self.scan_twenty_seven_bit_int();
self.set_math_char(self.cur_val / 4096);
}
253 => { // mmode+math_comp
let t10 = self.new_noad();
let t11 = self.cur_list.tail_field as usize;
self.mem[t11].set_rh(t10);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t12 = self.cur_list.tail_field as usize;
let t13 = self.cur_chr;
self.mem[t12].set_b0(t13);
self.scan_math(self.cur_list.tail_field + 1);
}
254 => { // mmode+limit_switch
self.math_limit_switch();
}
269 => { // mmode+radical
self.math_radical();
}
248 | 249 => { // mmode+accent, mmode+math_accent
self.math_ac();
}
259 => { // mmode+vcenter
self.scan_spec(VCENTER_GROUP, false);
self.normal_paragraph();
self.push_nest();
self.cur_list.mode_field = -VMODE;
self.cur_list.aux_field.set_int(-65536000);
if self.eqtb[(EVERY_VBOX_LOC - ACTIVE_BASE) as usize].rh() != 0 {
self.begin_token_list(self.eqtb[(EVERY_VBOX_LOC - ACTIVE_BASE) as usize].rh(), EVERY_VBOX_TEXT);
}
}
256 => { // mmode+math_style
let t14 = self.new_style(self.cur_chr);
let t15 = self.cur_list.tail_field as usize;
self.mem[t15].set_rh(t14);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
258 => { // mmode+non_script
let t16 = self.new_glue(self.size.mem_bot);
let t17 = self.cur_list.tail_field as usize;
self.mem[t17].set_rh(t16);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
let t18 = self.cur_list.tail_field as usize;
self.mem[t18].set_b1(COND_MATH_GLUE);
}
257 => { // mmode+math_choice
self.append_choices();
}
211 | 210 => { // mmode+sub_mark, mmode+sup_mark
self.sub_sup();
}
255 => { // mmode+above
self.math_fraction();
}
252 => { // mmode+left_right
self.math_left_right();
}
206 => { // mmode+math_shift
if self.cur_group == MATH_SHIFT_GROUP {
self.after_math();
} else {
self.off_save();
}
}
72 | 173 | 274 | 73 | 174 | 275 | 74 | 175 | 276 | 75 | 176 | 277 | 76 | 177 | 278 | 77 | 178 | 279 | 78 | 179 | 280 | 79 | 180 | 281 | 80 | 181 | 282 | 81 | 182 | 283 | 82 | 183 | 284 | 83 | 184 | 285 | 84 | 185 | 286 | 85 | 186 | 287 | 86 | 187 | 288 | 87 | 188 | 289 | 88 | 189 | 290 | 89 | 190 | 291 | 90 | 191 | 292 | 91 | 192 | 293 | 92 | 193 | 294 | 93 | 194 | 295 | 94 | 195 | 296 | 95 | 196 | 297 | 96 | 197 | 298 | 97 | 198 | 299 | 98 | 199 | 300 | 99 | 200 | 301 | 100 | 201 | 302 | 101 | 202 | 303 => { // vmode+toks_register, hmode+toks_register, mmode+toks_register, vmode+assign_toks, hmode+assign_toks, mmode+assign_toks, vmode+assign_int, hmode+assign_int, mmode+assign_int, vmode+assign_dimen, hmode+assign_dimen, mmode+assign_dimen, vmode+assign_glue, hmode+assign_glue, mmode+assign_glue, vmode+assign_mu_glue, hmode+assign_mu_glue, mmode+assign_mu_glue, vmode+assign_font_dimen, hmode+assign_font_dimen, mmode+assign_font_dimen, vmode+assign_font_int, hmode+assign_font_int, mmode+assign_font_int, vmode+set_aux, hmode+set_aux, mmode+set_aux, vmode+set_prev_graf, hmode+set_prev_graf, mmode+set_prev_graf, vmode+set_page_dimen, hmode+set_page_dimen, mmode+set_page_dimen, vmode+set_page_int, hmode+set_page_int, mmode+set_page_int, vmode+set_box_dimen, hmode+set_box_dimen, mmode+set_box_dimen, vmode+set_shape, hmode+set_shape, mmode+set_shape, vmode+def_code, hmode+def_code, mmode+def_code, vmode+def_family, hmode+def_family, mmode+def_family, vmode+set_font, hmode+set_font, mmode+set_font, vmode+def_font, hmode+def_font, mmode+def_font, vmode+register, hmode+register, mmode+register, vmode+advance, hmode+advance, mmode+advance, vmode+multiply, hmode+multiply, mmode+multiply, vmode+divide, hmode+divide, mmode+divide, vmode+prefix, hmode+prefix, mmode+prefix, vmode+let, hmode+let, mmode+let, vmode+shorthand_def, hmode+shorthand_def, mmode+shorthand_def, vmode+read_to_cs, hmode+read_to_cs, mmode+read_to_cs, vmode+def, hmode+def, mmode+def, vmode+set_box, hmode+set_box, mmode+set_box, vmode+hyph_data, hmode+hyph_data, mmode+hyph_data, vmode+set_interaction, hmode+set_interaction, mmode+set_interaction
self.prefixed_command();
}
41 | 142 | 243 => { // vmode+after_assignment, hmode+after_assignment, mmode+after_assignment
self.get_token();
self.after_token = self.cur_tok;
}
42 | 143 | 244 => { // vmode+after_group, hmode+after_group, mmode+after_group
self.get_token();
self.save_for_after(self.cur_tok);
}
61 | 162 | 263 => { // vmode+in_stream, hmode+in_stream, mmode+in_stream
self.open_or_close_in();
}
59 | 160 | 261 => { // vmode+message, hmode+message, mmode+message
self.issue_message();
}
58 | 159 | 260 => { // vmode+case_shift, hmode+case_shift, mmode+case_shift
self.shift_case();
}
20 | 121 | 222 => { // vmode+xray, hmode+xray, mmode+xray
self.show_whatever();
}
60 | 161 | 262 => { // vmode+extension, hmode+extension, mmode+extension
self.do_extension();
}
_ => {
}
}
{ state1 = 1; continue 'go1; };
state1 = 3; }
3 => {
self.main_s = self.eqtb[(SF_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
if self.main_s == 1000 {
self.cur_list.aux_field.set_lh(1000);
} else {
if self.main_s < 1000 {
if self.main_s > 0 {
self.cur_list.aux_field.set_lh(self.main_s);
}
} else {
if self.cur_list.aux_field.lh() < 1000 {
self.cur_list.aux_field.set_lh(1000);
} else {
self.cur_list.aux_field.set_lh(self.main_s);
}
}
}
self.main_f = self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh();
self.bchar = self.font_bchar[(self.main_f - FONT_BASE) as usize];
self.false_bchar = self.font_false_bchar[(self.main_f - FONT_BASE) as usize];
if self.cur_list.mode_field > 0 {
if self.eqtb[(INT_BASE + LANGUAGE_CODE - ACTIVE_BASE) as usize].int() != self.cur_list.aux_field.rh() {
self.fix_language();
}
}
self.lig_stack = self.avail;
if self.lig_stack == 0 {
self.lig_stack = self.get_avail();
} else {
self.avail = self.mem[self.lig_stack as usize].rh();
let t19 = self.lig_stack as usize;
self.mem[t19].set_rh(0);
self.dyn_used = self.dyn_used + 1;
}
let t20 = self.lig_stack as usize;
let t21 = self.main_f;
self.mem[t20].set_b0(t21);
self.cur_l = self.cur_chr + MIN_QUARTERWORD;
let t22 = self.lig_stack as usize;
let t23 = self.cur_l;
self.mem[t22].set_b1(t23);
self.cur_q = self.cur_list.tail_field;
if self.cancel_boundary {
self.cancel_boundary = false;
self.main_k = NON_ADDRESS;
} else {
self.main_k = self.bchar_label[(self.main_f - FONT_BASE) as usize];
}
if self.main_k == NON_ADDRESS {
{ state1 = 7; continue 'go1; };
}
self.cur_r = self.cur_l;
self.cur_l = 256 + MIN_QUARTERWORD;
{ state1 = 11; continue 'go1; };
state1 = 4; }
4 => {
if self.cur_l < (256 + MIN_QUARTERWORD) {
if self.mem[self.cur_q as usize].rh() > 0 {
if self.mem[self.cur_list.tail_field as usize].b1() == (self.hyphen_char[(self.main_f - FONT_BASE) as usize] + MIN_QUARTERWORD) {
self.ins_disc = true;
}
}
if self.ligature_present {
self.main_p = self.new_ligature(self.main_f, self.cur_l, self.mem[self.cur_q as usize].rh());
if self.lft_hit {
let t24 = self.main_p as usize;
self.mem[t24].set_b1(2);
self.lft_hit = false;
}
if self.rt_hit {
if self.lig_stack == 0 {
let t25 = self.main_p as usize;
let t26 = self.mem[self.main_p as usize].b1() + 1;
self.mem[t25].set_b1(t26);
self.rt_hit = false;
}
}
let t27 = self.cur_q as usize;
let t28 = self.main_p;
self.mem[t27].set_rh(t28);
self.cur_list.tail_field = self.main_p;
self.ligature_present = false;
}
if self.ins_disc {
self.ins_disc = false;
if self.cur_list.mode_field > 0 {
let t29 = self.new_disc();
let t30 = self.cur_list.tail_field as usize;
self.mem[t30].set_rh(t29);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
}
}
state1 = 5; }
5 => {
if self.lig_stack == 0 {
{ state1 = 2; continue 'go1; };
}
self.cur_q = self.cur_list.tail_field;
self.cur_l = self.mem[self.lig_stack as usize].b1();
state1 = 6; }
6 => {
if !(self.lig_stack >= self.hi_mem_min) {
{ state1 = 13; continue 'go1; };
}
state1 = 7; }
7 => {
if (self.cur_chr < i32::from(self.font_bc[(self.main_f - FONT_BASE) as usize])) || (self.cur_chr > i32::from(self.font_ec[(self.main_f - FONT_BASE) as usize])) {
self.char_warning(self.main_f, self.cur_chr);
let t31 = self.lig_stack as usize;
let t32 = self.avail;
self.mem[t31].set_rh(t32);
self.avail = self.lig_stack;
self.dyn_used = self.dyn_used - 1;
{ state1 = 1; continue 'go1; };
}
self.main_i = self.font_info[(self.char_base[(self.main_f - FONT_BASE) as usize] + self.cur_l) as usize];
if !(self.main_i.b0() > MIN_QUARTERWORD) {
self.char_warning(self.main_f, self.cur_chr);
let t33 = self.lig_stack as usize;
let t34 = self.avail;
self.mem[t33].set_rh(t34);
self.avail = self.lig_stack;
self.dyn_used = self.dyn_used - 1;
{ state1 = 1; continue 'go1; };
}
let t35 = self.cur_list.tail_field as usize;
let t36 = self.lig_stack;
self.mem[t35].set_rh(t36);
self.cur_list.tail_field = self.lig_stack;
state1 = 8; }
8 => {
self.get_next();
if self.cur_cmd == LETTER {
{ state1 = 9; continue 'go1; };
}
if self.cur_cmd == OTHER_CHAR {
{ state1 = 9; continue 'go1; };
}
if self.cur_cmd == CHAR_GIVEN {
{ state1 = 9; continue 'go1; };
}
self.x_token();
if self.cur_cmd == LETTER {
{ state1 = 9; continue 'go1; };
}
if self.cur_cmd == OTHER_CHAR {
{ state1 = 9; continue 'go1; };
}
if self.cur_cmd == CHAR_GIVEN {
{ state1 = 9; continue 'go1; };
}
if self.cur_cmd == CHAR_NUM {
self.scan_char_num();
self.cur_chr = self.cur_val;
{ state1 = 9; continue 'go1; };
}
if self.cur_cmd == NO_BOUNDARY {
self.bchar = 256 + MIN_QUARTERWORD;
}
self.cur_r = self.bchar;
self.lig_stack = 0;
{ state1 = 10; continue 'go1; };
state1 = 9; }
9 => {
self.main_s = self.eqtb[(SF_CODE_BASE + self.cur_chr - ACTIVE_BASE) as usize].rh();
if self.main_s == 1000 {
self.cur_list.aux_field.set_lh(1000);
} else {
if self.main_s < 1000 {
if self.main_s > 0 {
self.cur_list.aux_field.set_lh(self.main_s);
}
} else {
if self.cur_list.aux_field.lh() < 1000 {
self.cur_list.aux_field.set_lh(1000);
} else {
self.cur_list.aux_field.set_lh(self.main_s);
}
}
}
self.lig_stack = self.avail;
if self.lig_stack == 0 {
self.lig_stack = self.get_avail();
} else {
self.avail = self.mem[self.lig_stack as usize].rh();
let t37 = self.lig_stack as usize;
self.mem[t37].set_rh(0);
self.dyn_used = self.dyn_used + 1;
}
let t38 = self.lig_stack as usize;
let t39 = self.main_f;
self.mem[t38].set_b0(t39);
self.cur_r = self.cur_chr + MIN_QUARTERWORD;
let t40 = self.lig_stack as usize;
let t41 = self.cur_r;
self.mem[t40].set_b1(t41);
if self.cur_r == self.false_bchar {
self.cur_r = 256 + MIN_QUARTERWORD;
}
state1 = 10; }
10 => {
if ((self.main_i.b2() - MIN_QUARTERWORD) % 4) != LIG_TAG {
{ state1 = 4; continue 'go1; };
}
if self.cur_r == (256 + MIN_QUARTERWORD) {
{ state1 = 4; continue 'go1; };
}
self.main_k = self.lig_kern_base[(self.main_f - FONT_BASE) as usize] + self.main_i.b3();
self.main_j = self.font_info[self.main_k as usize];
if self.main_j.b0() <= (128 + MIN_QUARTERWORD) {
{ state1 = 12; continue 'go1; };
}
self.main_k = (((self.lig_kern_base[(self.main_f - FONT_BASE) as usize] + (256 * self.main_j.b2())) + self.main_j.b3()) + 32768) - (256 * (128 + MIN_QUARTERWORD));
state1 = 11; }
11 => {
self.main_j = self.font_info[self.main_k as usize];
state1 = 12; }
12 => {
if self.main_j.b1() == self.cur_r {
if self.main_j.b0() <= (128 + MIN_QUARTERWORD) {
if self.main_j.b2() >= (128 + MIN_QUARTERWORD) {
if self.cur_l < (256 + MIN_QUARTERWORD) {
if self.mem[self.cur_q as usize].rh() > 0 {
if self.mem[self.cur_list.tail_field as usize].b1() == (self.hyphen_char[(self.main_f - FONT_BASE) as usize] + MIN_QUARTERWORD) {
self.ins_disc = true;
}
}
if self.ligature_present {
self.main_p = self.new_ligature(self.main_f, self.cur_l, self.mem[self.cur_q as usize].rh());
if self.lft_hit {
let t42 = self.main_p as usize;
self.mem[t42].set_b1(2);
self.lft_hit = false;
}
if self.rt_hit {
if self.lig_stack == 0 {
let t43 = self.main_p as usize;
let t44 = self.mem[self.main_p as usize].b1() + 1;
self.mem[t43].set_b1(t44);
self.rt_hit = false;
}
}
let t45 = self.cur_q as usize;
let t46 = self.main_p;
self.mem[t45].set_rh(t46);
self.cur_list.tail_field = self.main_p;
self.ligature_present = false;
}
if self.ins_disc {
self.ins_disc = false;
if self.cur_list.mode_field > 0 {
let t47 = self.new_disc();
let t48 = self.cur_list.tail_field as usize;
self.mem[t48].set_rh(t47);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
}
}
let t49 = self.new_kern(self.font_info[((self.kern_base[(self.main_f - FONT_BASE) as usize] + (256 * self.main_j.b2())) + self.main_j.b3()) as usize].int());
let t50 = self.cur_list.tail_field as usize;
self.mem[t50].set_rh(t49);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
{ state1 = 5; continue 'go1; };
}
if self.cur_l == (256 + MIN_QUARTERWORD) {
self.lft_hit = true;
} else {
if self.lig_stack == 0 {
self.rt_hit = true;
}
}
if self.interrupt != 0 {
self.pause_for_instructions();
}
match self.main_j.b2() {
1 | 5 => { // 1+min_quarterword, 5+min_quarterword
self.cur_l = self.main_j.b3();
self.main_i = self.font_info[(self.char_base[(self.main_f - FONT_BASE) as usize] + self.cur_l) as usize];
self.ligature_present = true;
}
2 | 6 => { // 2+min_quarterword, 6+min_quarterword
self.cur_r = self.main_j.b3();
if self.lig_stack == 0 {
self.lig_stack = self.new_lig_item(self.cur_r);
self.bchar = 256 + MIN_QUARTERWORD;
} else {
if self.lig_stack >= self.hi_mem_min {
self.main_p = self.lig_stack;
self.lig_stack = self.new_lig_item(self.cur_r);
let t51 = (self.lig_stack + 1) as usize;
let t52 = self.main_p;
self.mem[t51].set_rh(t52);
} else {
let t53 = self.lig_stack as usize;
let t54 = self.cur_r;
self.mem[t53].set_b1(t54);
}
}
}
3 => { // 3+min_quarterword
self.cur_r = self.main_j.b3();
self.main_p = self.lig_stack;
self.lig_stack = self.new_lig_item(self.cur_r);
let t55 = self.lig_stack as usize;
let t56 = self.main_p;
self.mem[t55].set_rh(t56);
}
7 | 11 => { // 7+min_quarterword, 11+min_quarterword
if self.cur_l < (256 + MIN_QUARTERWORD) {
if self.mem[self.cur_q as usize].rh() > 0 {
if self.mem[self.cur_list.tail_field as usize].b1() == (self.hyphen_char[(self.main_f - FONT_BASE) as usize] + MIN_QUARTERWORD) {
self.ins_disc = true;
}
}
if self.ligature_present {
self.main_p = self.new_ligature(self.main_f, self.cur_l, self.mem[self.cur_q as usize].rh());
if self.lft_hit {
let t57 = self.main_p as usize;
self.mem[t57].set_b1(2);
self.lft_hit = false;
}
if false {
if self.lig_stack == 0 {
let t58 = self.main_p as usize;
let t59 = self.mem[self.main_p as usize].b1() + 1;
self.mem[t58].set_b1(t59);
self.rt_hit = false;
}
}
let t60 = self.cur_q as usize;
let t61 = self.main_p;
self.mem[t60].set_rh(t61);
self.cur_list.tail_field = self.main_p;
self.ligature_present = false;
}
if self.ins_disc {
self.ins_disc = false;
if self.cur_list.mode_field > 0 {
let t62 = self.new_disc();
let t63 = self.cur_list.tail_field as usize;
self.mem[t63].set_rh(t62);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
}
}
self.cur_q = self.cur_list.tail_field;
self.cur_l = self.main_j.b3();
self.main_i = self.font_info[(self.char_base[(self.main_f - FONT_BASE) as usize] + self.cur_l) as usize];
self.ligature_present = true;
}
_ => {
self.cur_l = self.main_j.b3();
self.ligature_present = true;
if self.lig_stack == 0 {
{ state1 = 4; continue 'go1; };
} else {
{ state1 = 6; continue 'go1; };
}
}
}
if self.main_j.b2() > (4 + MIN_QUARTERWORD) {
if self.main_j.b2() != (7 + MIN_QUARTERWORD) {
{ state1 = 4; continue 'go1; };
}
}
if self.cur_l < (256 + MIN_QUARTERWORD) {
{ state1 = 10; continue 'go1; };
}
self.main_k = self.bchar_label[(self.main_f - FONT_BASE) as usize];
{ state1 = 11; continue 'go1; };
}
}
if self.main_j.b0() == (0 + MIN_QUARTERWORD) {
self.main_k = self.main_k + 1;
} else {
if self.main_j.b0() >= (128 + MIN_QUARTERWORD) {
{ state1 = 4; continue 'go1; };
}
self.main_k = ((self.main_k + self.main_j.b0()) - MIN_QUARTERWORD) + 1;
}
{ state1 = 11; continue 'go1; };
state1 = 13; }
13 => {
self.main_p = self.mem[(self.lig_stack + 1) as usize].rh();
if self.main_p > 0 {
let t64 = self.cur_list.tail_field as usize;
let t65 = self.main_p;
self.mem[t64].set_rh(t65);
self.cur_list.tail_field = self.mem[self.cur_list.tail_field as usize].rh();
}
self.temp_ptr = self.lig_stack;
self.lig_stack = self.mem[self.temp_ptr as usize].rh();
self.free_node(self.temp_ptr, SMALL_NODE_SIZE);
self.main_i = self.font_info[(self.char_base[(self.main_f - FONT_BASE) as usize] + self.cur_l) as usize];
self.ligature_present = true;
if self.lig_stack == 0 {
if self.main_p > 0 {
{ state1 = 8; continue 'go1; };
} else {
self.cur_r = self.bchar;
}
} else {
self.cur_r = self.mem[self.lig_stack as usize].b1();
}
{ state1 = 10; continue 'go1; };
state1 = 14; }
14 => {
if self.eqtb[(GLUE_BASE + SPACE_SKIP_CODE - ACTIVE_BASE) as usize].rh() == self.size.mem_bot {
self.main_p = self.font_glue[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize];
if self.main_p == 0 {
self.main_p = self.new_spec(self.size.mem_bot);
self.main_k = self.param_base[(self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize] + SPACE_CODE;
let t66 = (self.main_p + WIDTH_OFFSET) as usize;
let t67 = self.font_info[self.main_k as usize].int();
self.mem[t66].set_int(t67);
let t68 = (self.main_p + 2) as usize;
let t69 = self.font_info[(self.main_k + 1) as usize].int();
self.mem[t68].set_int(t69);
let t70 = (self.main_p + 3) as usize;
let t71 = self.font_info[(self.main_k + 2) as usize].int();
self.mem[t70].set_int(t71);
let t72 = (self.eqtb[(CUR_FONT_LOC - ACTIVE_BASE) as usize].rh() - FONT_BASE) as usize;
let t73 = self.main_p;
self.font_glue[t72] = t73;
}
self.temp_ptr = self.new_glue(self.main_p);
} else {
self.temp_ptr = self.new_param_glue(SPACE_SKIP_CODE);
}
let t74 = self.cur_list.tail_field as usize;
let t75 = self.temp_ptr;
self.mem[t74].set_rh(t75);
self.cur_list.tail_field = self.temp_ptr;
{ state1 = 1; continue 'go1; };
state1 = 15; }
_ => {
break; }
} }
}

pub fn open_fmt_file(&mut self) -> bool {
let mut result: bool = Default::default();
let mut j: i32 = Default::default();
j = self.cur_input.loc_field;
'exit_on1: {
'found_on1: {
if i32::from(self.buffer[self.cur_input.loc_field as usize]) == 38 {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
j = self.cur_input.loc_field;
let t2 = self.last as usize;
let t3 = (32) as u8;
self.buffer[t2] = t3;
while i32::from(self.buffer[j as usize]) != 32 {
j = j + 1;
}
self.pack_buffered_name(0, self.cur_input.loc_field, j - 1);
if self.w_open_in(Stream::FmtFile) {
break 'found_on1;
}
self.pack_buffered_name(FORMAT_AREA_LENGTH, self.cur_input.loc_field, j - 1);
if self.w_open_in(Stream::FmtFile) {
break 'found_on1;
}
self.write_text(Stream::TermOut, "Sorry, I can't find that format;");
self.write_text(Stream::TermOut, " will try PLAIN.");
self.write_byte(Stream::TermOut, b'\n');
self.flush_terminal();
}
self.pack_buffered_name(FORMAT_DEFAULT_LENGTH - FORMAT_EXT_LENGTH, 1, 0);
if !self.w_open_in(Stream::FmtFile) {
self.write_text(Stream::TermOut, "I can't find the PLAIN format file!");
self.write_byte(Stream::TermOut, b'\n');
result = false;
break 'exit_on1;
}
}
self.cur_input.loc_field = j;
result = true;
}
result }

pub fn load_fmt_file(&mut self) -> bool {
let mut result: bool = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut x: i32 = Default::default();
let mut w: Word = Default::default();
x = self.host.fmt_file.now().int();
'exit_on1: {
'bad_fmt_on1: {
if x != 0 {
break 'bad_fmt_on1;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 1) {
break 'bad_fmt_on1;
} else {
self.etex_mode = x;
}
if self.etex_mode == 1 {
self.max_reg_num = 32767;
self.max_reg_help_line = 1404;
} else {
self.max_reg_num = 255;
self.max_reg_help_line = 697;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x != self.size.mem_bot {
break 'bad_fmt_on1;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x != self.size.mem_top {
break 'bad_fmt_on1;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x != EQTB_SIZE {
break 'bad_fmt_on1;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x != HASH_PRIME {
break 'bad_fmt_on1;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x != HYPH_SIZE {
break 'bad_fmt_on1;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x < 0 {
break 'bad_fmt_on1;
}
if x > self.size.pool_size {
self.write_text(Stream::TermOut, "---! Must increase the ");
self.write_text(Stream::TermOut, "string pool size");
self.write_byte(Stream::TermOut, b'\n');
break 'bad_fmt_on1;
} else {
self.pool_ptr = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x < 0 {
break 'bad_fmt_on1;
}
if x > self.size.max_strings {
self.write_text(Stream::TermOut, "---! Must increase the ");
self.write_text(Stream::TermOut, "max strings");
self.write_byte(Stream::TermOut, b'\n');
break 'bad_fmt_on1;
} else {
self.str_ptr = x;
}
for t2 in 0..=self.str_ptr { k = t2;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.pool_ptr) {
break 'bad_fmt_on1;
} else {
self.str_start[k as usize] = x;
}
}
k = 0;
while (k + 4) < self.pool_ptr {
self.host.fmt_file.get();
w = self.host.fmt_file.now();
self.str_pool[k as usize] = (w.b0() - MIN_QUARTERWORD) as u8;
self.str_pool[(k + 1) as usize] = (w.b1() - MIN_QUARTERWORD) as u8;
self.str_pool[(k + 2) as usize] = (w.b2() - MIN_QUARTERWORD) as u8;
self.str_pool[(k + 3) as usize] = (w.b3() - MIN_QUARTERWORD) as u8;
k = k + 4;
}
k = self.pool_ptr - 4;
self.host.fmt_file.get();
w = self.host.fmt_file.now();
self.str_pool[k as usize] = (w.b0() - MIN_QUARTERWORD) as u8;
self.str_pool[(k + 1) as usize] = (w.b1() - MIN_QUARTERWORD) as u8;
self.str_pool[(k + 2) as usize] = (w.b2() - MIN_QUARTERWORD) as u8;
self.str_pool[(k + 3) as usize] = (w.b3() - MIN_QUARTERWORD) as u8;
self.init_str_ptr = self.str_ptr;
self.init_pool_ptr = self.pool_ptr;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < (((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1) + 1000)) || (x > ((self.size.mem_top - 13) - 1)) {
break 'bad_fmt_on1;
} else {
self.lo_mem_max = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < (((((((self.size.mem_bot + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) + GLUE_SPEC_SIZE) - 1) + 1)) || (x > self.lo_mem_max) {
break 'bad_fmt_on1;
} else {
self.rover = x;
}
if self.etex_mode == 1 {
for t12 in INT_VAL..=TOK_VAL { k = t12;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.lo_mem_max) {
break 'bad_fmt_on1;
} else {
self.sa_root[(k - INT_VAL) as usize] = x;
}
}
}
p = self.size.mem_bot;
q = self.rover;
loop {
for t14 in p..=q + 1 { k = t14;
self.host.fmt_file.get();
let t15 = k as usize;
let t16 = self.host.fmt_file.now();
self.mem[t15] = t16;
}
p = q + self.mem[q as usize].lh();
if (p > self.lo_mem_max) || ((q >= self.mem[(q + 1) as usize].rh()) && (self.mem[(q + 1) as usize].rh() != self.rover)) {
break 'bad_fmt_on1;
}
q = self.mem[(q + 1) as usize].rh();
if q == self.rover { break; } }
for t17 in p..=self.lo_mem_max { k = t17;
self.host.fmt_file.get();
let t18 = k as usize;
let t19 = self.host.fmt_file.now();
self.mem[t18] = t19;
}
if self.size.mem_min < (self.size.mem_bot - 2) {
p = self.mem[(self.rover + 1) as usize].lh();
q = self.size.mem_min + 1;
self.mem[self.size.mem_min as usize].set_rh(0);
self.mem[self.size.mem_min as usize].set_lh(0);
self.mem[(p + 1) as usize].set_rh(q);
let t23 = (self.rover + 1) as usize;
self.mem[t23].set_lh(q);
let t24 = (q + 1) as usize;
let t25 = self.rover;
self.mem[t24].set_rh(t25);
self.mem[(q + 1) as usize].set_lh(p);
self.mem[q as usize].set_rh(268435455);
self.mem[q as usize].set_lh(self.size.mem_bot - q);
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < (self.lo_mem_max + 1)) || (x > (self.size.mem_top - 13)) {
break 'bad_fmt_on1;
} else {
self.hi_mem_min = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.size.mem_top) {
break 'bad_fmt_on1;
} else {
self.avail = x;
}
self.mem_end = self.size.mem_top;
for t29 in self.hi_mem_min..=self.mem_end { k = t29;
self.host.fmt_file.get();
let t30 = k as usize;
let t31 = self.host.fmt_file.now();
self.mem[t30] = t31;
}
self.host.fmt_file.get();
self.var_used = self.host.fmt_file.now().int();
self.host.fmt_file.get();
self.dyn_used = self.host.fmt_file.now().int();
k = ACTIVE_BASE;
loop {
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 1) || ((k + x) > (EQTB_SIZE + 1)) {
break 'bad_fmt_on1;
}
for t32 in k..=(k + x) - 1 { j = t32;
self.host.fmt_file.get();
let t33 = (j - ACTIVE_BASE) as usize;
let t34 = self.host.fmt_file.now();
self.eqtb[t33] = t34;
}
k = k + x;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || ((k + x) > (EQTB_SIZE + 1)) {
break 'bad_fmt_on1;
}
for t35 in k..=(k + x) - 1 { j = t35;
let t36 = (j - ACTIVE_BASE) as usize;
let t37 = self.eqtb[(k - 1 - ACTIVE_BASE) as usize];
self.eqtb[t36] = t37;
}
k = k + x;
if k > EQTB_SIZE { break; } }
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < HASH_BASE) || (x > FROZEN_CONTROL_SEQUENCE) {
break 'bad_fmt_on1;
} else {
self.par_loc = x;
}
self.par_token = 4095 + self.par_loc;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < HASH_BASE) || (x > FROZEN_CONTROL_SEQUENCE) {
break 'bad_fmt_on1;
} else {
self.write_loc = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < HASH_BASE) || (x > FROZEN_CONTROL_SEQUENCE) {
break 'bad_fmt_on1;
} else {
self.hash_used = x;
}
p = HASH_BASE - 1;
loop {
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < (p + 1)) || (x > self.hash_used) {
break 'bad_fmt_on1;
} else {
p = x;
}
self.host.fmt_file.get();
let t38 = (p - HASH_BASE) as usize;
let t39 = self.host.fmt_file.now();
self.hash[t38] = t39;
if p == self.hash_used { break; } }
for t40 in self.hash_used + 1..=UNDEFINED_CONTROL_SEQUENCE - 1 { p = t40;
self.host.fmt_file.get();
let t41 = (p - HASH_BASE) as usize;
let t42 = self.host.fmt_file.now();
self.hash[t41] = t42;
}
self.host.fmt_file.get();
self.cs_count = self.host.fmt_file.now().int();
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x < 7 {
break 'bad_fmt_on1;
}
if x > self.size.font_mem_size {
self.write_text(Stream::TermOut, "---! Must increase the ");
self.write_text(Stream::TermOut, "font mem size");
self.write_byte(Stream::TermOut, b'\n');
break 'bad_fmt_on1;
} else {
self.fmem_ptr = x;
}
for t43 in 0..=self.fmem_ptr - 1 { k = t43;
self.host.fmt_file.get();
let t44 = k as usize;
let t45 = self.host.fmt_file.now();
self.font_info[t44] = t45;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x < FONT_BASE {
break 'bad_fmt_on1;
}
if x > self.size.font_max {
self.write_text(Stream::TermOut, "---! Must increase the ");
self.write_text(Stream::TermOut, "font max");
self.write_byte(Stream::TermOut, b'\n');
break 'bad_fmt_on1;
} else {
self.font_ptr = x;
}
for t46 in FONT_BASE..=self.font_ptr { k = t46;
self.host.fmt_file.get();
let t47 = (k - FONT_BASE) as usize;
let t48 = self.host.fmt_file.now();
self.font_check[t47] = t48;
self.host.fmt_file.get();
let t49 = (k - FONT_BASE) as usize;
let t50 = self.host.fmt_file.now().int();
self.font_size[t49] = t50;
self.host.fmt_file.get();
let t51 = (k - FONT_BASE) as usize;
let t52 = self.host.fmt_file.now().int();
self.font_dsize[t51] = t52;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 268435455) {
break 'bad_fmt_on1;
} else {
self.font_params[(k - FONT_BASE) as usize] = x;
}
self.host.fmt_file.get();
let t54 = (k - FONT_BASE) as usize;
let t55 = self.host.fmt_file.now().int();
self.hyphen_char[t54] = t55;
self.host.fmt_file.get();
let t56 = (k - FONT_BASE) as usize;
let t57 = self.host.fmt_file.now().int();
self.skew_char[t56] = t57;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.str_ptr) {
break 'bad_fmt_on1;
} else {
self.font_name[(k - FONT_BASE) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.str_ptr) {
break 'bad_fmt_on1;
} else {
self.font_area[(k - FONT_BASE) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 255) {
break 'bad_fmt_on1;
} else {
self.font_bc[(k - FONT_BASE) as usize] = (x) as u8;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 255) {
break 'bad_fmt_on1;
} else {
self.font_ec[(k - FONT_BASE) as usize] = (x) as u8;
}
self.host.fmt_file.get();
let t62 = (k - FONT_BASE) as usize;
let t63 = self.host.fmt_file.now().int();
self.char_base[t62] = t63;
self.host.fmt_file.get();
let t64 = (k - FONT_BASE) as usize;
let t65 = self.host.fmt_file.now().int();
self.width_base[t64] = t65;
self.host.fmt_file.get();
let t66 = (k - FONT_BASE) as usize;
let t67 = self.host.fmt_file.now().int();
self.height_base[t66] = t67;
self.host.fmt_file.get();
let t68 = (k - FONT_BASE) as usize;
let t69 = self.host.fmt_file.now().int();
self.depth_base[t68] = t69;
self.host.fmt_file.get();
let t70 = (k - FONT_BASE) as usize;
let t71 = self.host.fmt_file.now().int();
self.italic_base[t70] = t71;
self.host.fmt_file.get();
let t72 = (k - FONT_BASE) as usize;
let t73 = self.host.fmt_file.now().int();
self.lig_kern_base[t72] = t73;
self.host.fmt_file.get();
let t74 = (k - FONT_BASE) as usize;
let t75 = self.host.fmt_file.now().int();
self.kern_base[t74] = t75;
self.host.fmt_file.get();
let t76 = (k - FONT_BASE) as usize;
let t77 = self.host.fmt_file.now().int();
self.exten_base[t76] = t77;
self.host.fmt_file.get();
let t78 = (k - FONT_BASE) as usize;
let t79 = self.host.fmt_file.now().int();
self.param_base[t78] = t79;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.lo_mem_max) {
break 'bad_fmt_on1;
} else {
self.font_glue[(k - FONT_BASE) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > (self.fmem_ptr - 1)) {
break 'bad_fmt_on1;
} else {
self.bchar_label[(k - FONT_BASE) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < MIN_QUARTERWORD) || (x > (256 + MIN_QUARTERWORD)) {
break 'bad_fmt_on1;
} else {
self.font_bchar[(k - FONT_BASE) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < MIN_QUARTERWORD) || (x > (256 + MIN_QUARTERWORD)) {
break 'bad_fmt_on1;
} else {
self.font_false_bchar[(k - FONT_BASE) as usize] = x;
}
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > HYPH_SIZE) {
break 'bad_fmt_on1;
} else {
self.hyph_count = x;
}
for t84 in 1..=self.hyph_count { k = t84;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > HYPH_SIZE) {
break 'bad_fmt_on1;
} else {
j = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.str_ptr) {
break 'bad_fmt_on1;
} else {
self.hyph_word[j as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 268435455) {
break 'bad_fmt_on1;
} else {
self.hyph_list[j as usize] = x;
}
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x < 0 {
break 'bad_fmt_on1;
}
if x > self.size.trie_size {
self.write_text(Stream::TermOut, "---! Must increase the ");
self.write_text(Stream::TermOut, "trie size");
self.write_byte(Stream::TermOut, b'\n');
break 'bad_fmt_on1;
} else {
j = x;
}
self.trie_max = j;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > j) {
break 'bad_fmt_on1;
} else {
self.hyph_start = x;
}
for t87 in 0..=j { k = t87;
self.host.fmt_file.get();
let t88 = k as usize;
let t89 = self.host.fmt_file.now();
self.trie[t88] = t89;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if x < 0 {
break 'bad_fmt_on1;
}
if x > self.size.trie_op_size {
self.write_text(Stream::TermOut, "---! Must increase the ");
self.write_text(Stream::TermOut, "trie op size");
self.write_byte(Stream::TermOut, b'\n');
break 'bad_fmt_on1;
} else {
j = x;
}
self.trie_op_ptr = j;
for t90 in 1..=j { k = t90;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 63) {
break 'bad_fmt_on1;
} else {
self.hyf_distance[(k - 1) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > 63) {
break 'bad_fmt_on1;
} else {
self.hyf_num[(k - 1) as usize] = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < MIN_QUARTERWORD) || (x > MAX_QUARTERWORD) {
break 'bad_fmt_on1;
} else {
self.hyf_next[(k - 1) as usize] = x;
}
}
for t94 in 0..=255 { k = t94;
self.trie_used[k as usize] = MIN_QUARTERWORD;
}
k = 256;
while j > 0 {
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > (k - 1)) {
break 'bad_fmt_on1;
} else {
k = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 1) || (x > j) {
break 'bad_fmt_on1;
} else {
x = x;
}
self.trie_used[k as usize] = x + MIN_QUARTERWORD;
j = j - x;
self.op_start[k as usize] = j - MIN_QUARTERWORD;
}
self.trie_not_ready = false;
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < BATCH_MODE) || (x > ERROR_STOP_MODE) {
break 'bad_fmt_on1;
} else {
self.interaction = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x < 0) || (x > self.str_ptr) {
break 'bad_fmt_on1;
} else {
self.format_ident = x;
}
self.host.fmt_file.get();
x = self.host.fmt_file.now().int();
if (x != 69069) || self.host.fmt_file.eof() {
break 'bad_fmt_on1;
}
result = true;
break 'exit_on1;
}
self.write_text(Stream::TermOut, "(Fatal format file error; I'm stymied)");
self.write_byte(Stream::TermOut, b'\n');
result = false;
}
result }

pub fn final_cleanup(&mut self) {
let mut c: i32 = Default::default();
c = self.cur_chr;
if c != 1 {
self.eqtb[(INT_BASE + NEW_LINE_CHAR_CODE - ACTIVE_BASE) as usize].set_int(-1);
}
if self.job_name == 0 {
self.open_log_file();
}
while self.input_ptr > 0 {
if self.cur_input.state_field == TOKEN_LIST {
self.end_token_list();
} else {
self.end_file_reading();
}
}
while self.open_parens > 0 {
self.print(1290);
self.open_parens = self.open_parens - 1;
}
if self.cur_level > LEVEL_ONE {
self.print_nl(40);
self.print_esc(1291);
self.print(1292);
self.print_int(self.cur_level - LEVEL_ONE);
self.print_char(41);
if self.etex_mode == 1 {
self.show_save_groups();
}
}
while self.cond_ptr != 0 {
self.print_nl(40);
self.print_esc(1291);
self.print(1293);
self.print_cmd_chr(IF_TEST, self.cur_if);
if self.if_line != 0 {
self.print(1294);
self.print_int(self.if_line);
}
self.print(1295);
self.if_line = self.mem[(self.cond_ptr + 1) as usize].int();
self.cur_if = self.mem[self.cond_ptr as usize].b1();
self.temp_ptr = self.cond_ptr;
self.cond_ptr = self.mem[self.cond_ptr as usize].rh();
self.free_node(self.temp_ptr, IF_NODE_SIZE);
}
if self.history != SPOTLESS {
if (self.history == WARNING_ISSUED) || (self.interaction < ERROR_STOP_MODE) {
if self.selector == TERM_AND_LOG {
self.selector = TERM_ONLY;
self.print_nl(1296);
self.selector = TERM_AND_LOG;
}
}
}
'exit_on1: {
if c == 1 {
for t3 in TOP_MARK_CODE..=SPLIT_BOT_MARK_CODE { c = t3;
if self.cur_mark[(c - TOP_MARK_CODE) as usize] != 0 {
self.delete_token_ref(self.cur_mark[(c - TOP_MARK_CODE) as usize]);
}
}
if self.sa_root[(MARK_VAL - INT_VAL) as usize] != 0 {
if self.do_marks(3, 0, self.sa_root[(MARK_VAL - INT_VAL) as usize]) {
self.sa_root[(MARK_VAL - INT_VAL) as usize] = 0;
}
}
for t5 in LAST_BOX_CODE..=VSPLIT_CODE { c = t5;
self.flush_node_list(self.disc_ptr[(c - COPY_CODE) as usize]);
}
if self.last_glue != 268435455 {
self.delete_glue_ref(self.last_glue);
}
self.store_fmt_file();
break 'exit_on1;
self.print_nl(1297);
break 'exit_on1;
}
}
}

pub fn init_prim(&mut self) {
self.no_new_control_sequence = false;
self.first = 0;
self.primitive(381, ASSIGN_GLUE, GLUE_BASE + LINE_SKIP_CODE);
self.primitive(382, ASSIGN_GLUE, GLUE_BASE + BASELINE_SKIP_CODE);
self.primitive(383, ASSIGN_GLUE, GLUE_BASE + PAR_SKIP_CODE);
self.primitive(384, ASSIGN_GLUE, GLUE_BASE + ABOVE_DISPLAY_SKIP_CODE);
self.primitive(385, ASSIGN_GLUE, GLUE_BASE + BELOW_DISPLAY_SKIP_CODE);
self.primitive(386, ASSIGN_GLUE, GLUE_BASE + ABOVE_DISPLAY_SHORT_SKIP_CODE);
self.primitive(387, ASSIGN_GLUE, GLUE_BASE + BELOW_DISPLAY_SHORT_SKIP_CODE);
self.primitive(388, ASSIGN_GLUE, GLUE_BASE + LEFT_SKIP_CODE);
self.primitive(389, ASSIGN_GLUE, GLUE_BASE + RIGHT_SKIP_CODE);
self.primitive(390, ASSIGN_GLUE, GLUE_BASE + TOP_SKIP_CODE);
self.primitive(391, ASSIGN_GLUE, GLUE_BASE + SPLIT_TOP_SKIP_CODE);
self.primitive(392, ASSIGN_GLUE, GLUE_BASE + TAB_SKIP_CODE);
self.primitive(393, ASSIGN_GLUE, GLUE_BASE + SPACE_SKIP_CODE);
self.primitive(394, ASSIGN_GLUE, GLUE_BASE + XSPACE_SKIP_CODE);
self.primitive(395, ASSIGN_GLUE, GLUE_BASE + PAR_FILL_SKIP_CODE);
self.primitive(396, ASSIGN_MU_GLUE, GLUE_BASE + THIN_MU_SKIP_CODE);
self.primitive(397, ASSIGN_MU_GLUE, GLUE_BASE + MED_MU_SKIP_CODE);
self.primitive(398, ASSIGN_MU_GLUE, GLUE_BASE + THICK_MU_SKIP_CODE);
self.primitive(403, ASSIGN_TOKS, OUTPUT_ROUTINE_LOC);
self.primitive(404, ASSIGN_TOKS, EVERY_PAR_LOC);
self.primitive(405, ASSIGN_TOKS, EVERY_MATH_LOC);
self.primitive(406, ASSIGN_TOKS, EVERY_DISPLAY_LOC);
self.primitive(407, ASSIGN_TOKS, EVERY_HBOX_LOC);
self.primitive(408, ASSIGN_TOKS, EVERY_VBOX_LOC);
self.primitive(409, ASSIGN_TOKS, EVERY_JOB_LOC);
self.primitive(410, ASSIGN_TOKS, EVERY_CR_LOC);
self.primitive(411, ASSIGN_TOKS, ERR_HELP_LOC);
self.primitive(425, ASSIGN_INT, INT_BASE + PRETOLERANCE_CODE);
self.primitive(426, ASSIGN_INT, INT_BASE + TOLERANCE_CODE);
self.primitive(427, ASSIGN_INT, INT_BASE + LINE_PENALTY_CODE);
self.primitive(428, ASSIGN_INT, INT_BASE + HYPHEN_PENALTY_CODE);
self.primitive(429, ASSIGN_INT, INT_BASE + EX_HYPHEN_PENALTY_CODE);
self.primitive(430, ASSIGN_INT, INT_BASE + CLUB_PENALTY_CODE);
self.primitive(431, ASSIGN_INT, INT_BASE + WIDOW_PENALTY_CODE);
self.primitive(432, ASSIGN_INT, INT_BASE + DISPLAY_WIDOW_PENALTY_CODE);
self.primitive(433, ASSIGN_INT, INT_BASE + BROKEN_PENALTY_CODE);
self.primitive(434, ASSIGN_INT, INT_BASE + BIN_OP_PENALTY_CODE);
self.primitive(435, ASSIGN_INT, INT_BASE + REL_PENALTY_CODE);
self.primitive(436, ASSIGN_INT, INT_BASE + PRE_DISPLAY_PENALTY_CODE);
self.primitive(437, ASSIGN_INT, INT_BASE + POST_DISPLAY_PENALTY_CODE);
self.primitive(438, ASSIGN_INT, INT_BASE + INTER_LINE_PENALTY_CODE);
self.primitive(439, ASSIGN_INT, INT_BASE + DOUBLE_HYPHEN_DEMERITS_CODE);
self.primitive(440, ASSIGN_INT, INT_BASE + FINAL_HYPHEN_DEMERITS_CODE);
self.primitive(441, ASSIGN_INT, INT_BASE + ADJ_DEMERITS_CODE);
self.primitive(442, ASSIGN_INT, INT_BASE + MAG_CODE);
self.primitive(443, ASSIGN_INT, INT_BASE + DELIMITER_FACTOR_CODE);
self.primitive(444, ASSIGN_INT, INT_BASE + LOOSENESS_CODE);
self.primitive(445, ASSIGN_INT, INT_BASE + TIME_CODE);
self.primitive(446, ASSIGN_INT, INT_BASE + DAY_CODE);
self.primitive(447, ASSIGN_INT, INT_BASE + MONTH_CODE);
self.primitive(448, ASSIGN_INT, INT_BASE + YEAR_CODE);
self.primitive(449, ASSIGN_INT, INT_BASE + SHOW_BOX_BREADTH_CODE);
self.primitive(450, ASSIGN_INT, INT_BASE + SHOW_BOX_DEPTH_CODE);
self.primitive(451, ASSIGN_INT, INT_BASE + HBADNESS_CODE);
self.primitive(452, ASSIGN_INT, INT_BASE + VBADNESS_CODE);
self.primitive(453, ASSIGN_INT, INT_BASE + PAUSING_CODE);
self.primitive(454, ASSIGN_INT, INT_BASE + TRACING_ONLINE_CODE);
self.primitive(455, ASSIGN_INT, INT_BASE + TRACING_MACROS_CODE);
self.primitive(456, ASSIGN_INT, INT_BASE + TRACING_STATS_CODE);
self.primitive(457, ASSIGN_INT, INT_BASE + TRACING_PARAGRAPHS_CODE);
self.primitive(458, ASSIGN_INT, INT_BASE + TRACING_PAGES_CODE);
self.primitive(459, ASSIGN_INT, INT_BASE + TRACING_OUTPUT_CODE);
self.primitive(460, ASSIGN_INT, INT_BASE + TRACING_LOST_CHARS_CODE);
self.primitive(461, ASSIGN_INT, INT_BASE + TRACING_COMMANDS_CODE);
self.primitive(462, ASSIGN_INT, INT_BASE + TRACING_RESTORES_CODE);
self.primitive(463, ASSIGN_INT, INT_BASE + UC_HYPH_CODE);
self.primitive(464, ASSIGN_INT, INT_BASE + OUTPUT_PENALTY_CODE);
self.primitive(465, ASSIGN_INT, INT_BASE + MAX_DEAD_CYCLES_CODE);
self.primitive(466, ASSIGN_INT, INT_BASE + HANG_AFTER_CODE);
self.primitive(467, ASSIGN_INT, INT_BASE + FLOATING_PENALTY_CODE);
self.primitive(468, ASSIGN_INT, INT_BASE + GLOBAL_DEFS_CODE);
self.primitive(469, ASSIGN_INT, INT_BASE + CUR_FAM_CODE);
self.primitive(470, ASSIGN_INT, INT_BASE + ESCAPE_CHAR_CODE);
self.primitive(471, ASSIGN_INT, INT_BASE + DEFAULT_HYPHEN_CHAR_CODE);
self.primitive(472, ASSIGN_INT, INT_BASE + DEFAULT_SKEW_CHAR_CODE);
self.primitive(473, ASSIGN_INT, INT_BASE + END_LINE_CHAR_CODE);
self.primitive(474, ASSIGN_INT, INT_BASE + NEW_LINE_CHAR_CODE);
self.primitive(475, ASSIGN_INT, INT_BASE + LANGUAGE_CODE);
self.primitive(476, ASSIGN_INT, INT_BASE + LEFT_HYPHEN_MIN_CODE);
self.primitive(477, ASSIGN_INT, INT_BASE + RIGHT_HYPHEN_MIN_CODE);
self.primitive(478, ASSIGN_INT, INT_BASE + HOLDING_INSERTS_CODE);
self.primitive(479, ASSIGN_INT, INT_BASE + ERROR_CONTEXT_LINES_CODE);
self.primitive(482, ASSIGN_DIMEN, DIMEN_BASE + PAR_INDENT_CODE);
self.primitive(483, ASSIGN_DIMEN, DIMEN_BASE + MATH_SURROUND_CODE);
self.primitive(484, ASSIGN_DIMEN, DIMEN_BASE + LINE_SKIP_LIMIT_CODE);
self.primitive(485, ASSIGN_DIMEN, DIMEN_BASE + HSIZE_CODE);
self.primitive(486, ASSIGN_DIMEN, DIMEN_BASE + VSIZE_CODE);
self.primitive(487, ASSIGN_DIMEN, DIMEN_BASE + MAX_DEPTH_CODE);
self.primitive(488, ASSIGN_DIMEN, DIMEN_BASE + SPLIT_MAX_DEPTH_CODE);
self.primitive(489, ASSIGN_DIMEN, DIMEN_BASE + BOX_MAX_DEPTH_CODE);
self.primitive(490, ASSIGN_DIMEN, DIMEN_BASE + HFUZZ_CODE);
self.primitive(491, ASSIGN_DIMEN, DIMEN_BASE + VFUZZ_CODE);
self.primitive(492, ASSIGN_DIMEN, DIMEN_BASE + DELIMITER_SHORTFALL_CODE);
self.primitive(493, ASSIGN_DIMEN, DIMEN_BASE + NULL_DELIMITER_SPACE_CODE);
self.primitive(494, ASSIGN_DIMEN, DIMEN_BASE + SCRIPT_SPACE_CODE);
self.primitive(495, ASSIGN_DIMEN, DIMEN_BASE + PRE_DISPLAY_SIZE_CODE);
self.primitive(496, ASSIGN_DIMEN, DIMEN_BASE + DISPLAY_WIDTH_CODE);
self.primitive(497, ASSIGN_DIMEN, DIMEN_BASE + DISPLAY_INDENT_CODE);
self.primitive(498, ASSIGN_DIMEN, DIMEN_BASE + OVERFULL_RULE_CODE);
self.primitive(499, ASSIGN_DIMEN, DIMEN_BASE + HANG_INDENT_CODE);
self.primitive(500, ASSIGN_DIMEN, DIMEN_BASE + H_OFFSET_CODE);
self.primitive(501, ASSIGN_DIMEN, DIMEN_BASE + V_OFFSET_CODE);
self.primitive(502, ASSIGN_DIMEN, DIMEN_BASE + EMERGENCY_STRETCH_CODE);
self.primitive(32, EX_SPACE, 0);
self.primitive(47, ITAL_CORR, 0);
self.primitive(511, ACCENT, 0);
self.primitive(512, ADVANCE, 0);
self.primitive(513, AFTER_ASSIGNMENT, 0);
self.primitive(514, AFTER_GROUP, 0);
self.primitive(515, BEGIN_GROUP, 0);
self.primitive(516, CHAR_NUM, 0);
self.primitive(507, CS_NAME, 0);
self.primitive(517, DELIM_NUM, 0);
self.primitive(518, DIVIDE, 0);
self.primitive(508, END_CS_NAME, 0);
self.primitive(519, END_GROUP, 0);
self.hash[(FROZEN_END_GROUP - HASH_BASE) as usize].set_rh(519);
let t2 = (FROZEN_END_GROUP - ACTIVE_BASE) as usize;
let t3 = self.eqtb[(self.cur_val - ACTIVE_BASE) as usize];
self.eqtb[t2] = t3;
self.primitive(520, EXPAND_AFTER, 0);
self.primitive(521, DEF_FONT, 0);
self.primitive(522, ASSIGN_FONT_DIMEN, 0);
self.primitive(523, HALIGN, 0);
self.primitive(524, HRULE, 0);
self.primitive(525, IGNORE_SPACES, 0);
self.primitive(331, INSERT, 0);
self.primitive(356, MARK, 0);
self.primitive(526, MATH_ACCENT, 0);
self.primitive(527, MATH_CHAR_NUM, 0);
self.primitive(528, MATH_CHOICE, 0);
self.primitive(529, MULTIPLY, 0);
self.primitive(530, NO_ALIGN, 0);
self.primitive(531, NO_BOUNDARY, 0);
self.primitive(532, NO_EXPAND, 0);
self.primitive(336, NON_SCRIPT, 0);
self.primitive(533, OMIT, 0);
self.primitive(534, SET_SHAPE, PAR_SHAPE_LOC);
self.primitive(535, BREAK_PENALTY, 0);
self.primitive(536, SET_PREV_GRAF, 0);
self.primitive(537, RADICAL, 0);
self.primitive(538, READ_TO_CS, 0);
self.primitive(539, RELAX, 256);
self.hash[(FROZEN_RELAX - HASH_BASE) as usize].set_rh(539);
let t5 = (FROZEN_RELAX - ACTIVE_BASE) as usize;
let t6 = self.eqtb[(self.cur_val - ACTIVE_BASE) as usize];
self.eqtb[t5] = t6;
self.primitive(540, SET_BOX, 0);
self.primitive(541, THE, 0);
self.primitive(412, TOKS_REGISTER, self.size.mem_bot);
self.primitive(357, VADJUST, 0);
self.primitive(542, VALIGN, 0);
self.primitive(543, VCENTER, 0);
self.primitive(544, VRULE, 0);
self.primitive(606, PAR_END, 256);
self.par_loc = self.cur_val;
self.par_token = 4095 + self.par_loc;
self.primitive(638, INPUT, 0);
self.primitive(639, INPUT, 1);
self.primitive(640, TOP_BOT_MARK, TOP_MARK_CODE);
self.primitive(641, TOP_BOT_MARK, FIRST_MARK_CODE);
self.primitive(642, TOP_BOT_MARK, BOT_MARK_CODE);
self.primitive(643, TOP_BOT_MARK, SPLIT_FIRST_MARK_CODE);
self.primitive(644, TOP_BOT_MARK, SPLIT_BOT_MARK_CODE);
self.primitive(480, REGISTER, self.size.mem_bot + INT_VAL);
self.primitive(503, REGISTER, self.size.mem_bot + DIMEN_VAL);
self.primitive(400, REGISTER, self.size.mem_bot + GLUE_VAL);
self.primitive(401, REGISTER, self.size.mem_bot + MU_VAL);
self.primitive(677, SET_AUX, HMODE);
self.primitive(678, SET_AUX, VMODE);
self.primitive(679, SET_PAGE_INT, 0);
self.primitive(680, SET_PAGE_INT, 1);
self.primitive(681, SET_BOX_DIMEN, WIDTH_OFFSET);
self.primitive(682, SET_BOX_DIMEN, HEIGHT_OFFSET);
self.primitive(683, SET_BOX_DIMEN, DEPTH_OFFSET);
self.primitive(684, LAST_ITEM, INT_VAL);
self.primitive(685, LAST_ITEM, DIMEN_VAL);
self.primitive(686, LAST_ITEM, GLUE_VAL);
self.primitive(687, LAST_ITEM, INPUT_LINE_NO_CODE);
self.primitive(688, LAST_ITEM, BADNESS_CODE);
self.primitive(744, CONVERT, NUMBER_CODE);
self.primitive(745, CONVERT, ROMAN_NUMERAL_CODE);
self.primitive(746, CONVERT, STRING_CODE);
self.primitive(747, CONVERT, MEANING_CODE);
self.primitive(748, CONVERT, FONT_NAME_CODE);
self.primitive(749, CONVERT, JOB_NAME_CODE);
self.primitive(767, IF_TEST, IF_CHAR_CODE);
self.primitive(768, IF_TEST, IF_CAT_CODE);
self.primitive(769, IF_TEST, IF_INT_CODE);
self.primitive(770, IF_TEST, IF_DIM_CODE);
self.primitive(771, IF_TEST, IF_ODD_CODE);
self.primitive(772, IF_TEST, IF_VMODE_CODE);
self.primitive(773, IF_TEST, IF_HMODE_CODE);
self.primitive(774, IF_TEST, IF_MMODE_CODE);
self.primitive(775, IF_TEST, IF_INNER_CODE);
self.primitive(776, IF_TEST, IF_VOID_CODE);
self.primitive(777, IF_TEST, IF_HBOX_CODE);
self.primitive(778, IF_TEST, IF_VBOX_CODE);
self.primitive(779, IF_TEST, IFX_CODE);
self.primitive(780, IF_TEST, IF_EOF_CODE);
self.primitive(781, IF_TEST, IF_TRUE_CODE);
self.primitive(782, IF_TEST, IF_FALSE_CODE);
self.primitive(783, IF_TEST, IF_CASE_CODE);
self.primitive(785, FI_OR_ELSE, FI_CODE);
self.hash[(FROZEN_FI - HASH_BASE) as usize].set_rh(785);
let t8 = (FROZEN_FI - ACTIVE_BASE) as usize;
let t9 = self.eqtb[(self.cur_val - ACTIVE_BASE) as usize];
self.eqtb[t8] = t9;
self.primitive(786, FI_OR_ELSE, OR_CODE);
self.primitive(787, FI_OR_ELSE, ELSE_CODE);
self.primitive(812, SET_FONT, FONT_BASE);
self.hash[(FROZEN_NULL_FONT - HASH_BASE) as usize].set_rh(812);
let t11 = (FROZEN_NULL_FONT - ACTIVE_BASE) as usize;
let t12 = self.eqtb[(self.cur_val - ACTIVE_BASE) as usize];
self.eqtb[t11] = t12;
self.primitive(910, TAB_MARK, SPAN_CODE);
self.primitive(911, CAR_RET, CR_CODE);
self.hash[(FROZEN_CR - HASH_BASE) as usize].set_rh(911);
let t14 = (FROZEN_CR - ACTIVE_BASE) as usize;
let t15 = self.eqtb[(self.cur_val - ACTIVE_BASE) as usize];
self.eqtb[t14] = t15;
self.primitive(912, CAR_RET, CR_CR_CODE);
self.hash[(FROZEN_END_TEMPLATE - HASH_BASE) as usize].set_rh(913);
self.hash[(FROZEN_ENDV - HASH_BASE) as usize].set_rh(913);
self.eqtb[(FROZEN_ENDV - ACTIVE_BASE) as usize].set_b0(ENDV);
self.eqtb[(FROZEN_ENDV - ACTIVE_BASE) as usize].set_rh(self.size.mem_top - 11);
self.eqtb[(FROZEN_ENDV - ACTIVE_BASE) as usize].set_b1(LEVEL_ONE);
let t21 = (FROZEN_END_TEMPLATE - ACTIVE_BASE) as usize;
let t22 = self.eqtb[(FROZEN_ENDV - ACTIVE_BASE) as usize];
self.eqtb[t21] = t22;
self.eqtb[(FROZEN_END_TEMPLATE - ACTIVE_BASE) as usize].set_b0(END_TEMPLATE);
self.primitive(982, SET_PAGE_DIMEN, 0);
self.primitive(983, SET_PAGE_DIMEN, 1);
self.primitive(984, SET_PAGE_DIMEN, 2);
self.primitive(985, SET_PAGE_DIMEN, 3);
self.primitive(986, SET_PAGE_DIMEN, 4);
self.primitive(987, SET_PAGE_DIMEN, 5);
self.primitive(988, SET_PAGE_DIMEN, 6);
self.primitive(989, SET_PAGE_DIMEN, 7);
self.primitive(346, STOP, 0);
self.primitive(1037, STOP, 1);
self.primitive(1038, HSKIP, SKIP_CODE);
self.primitive(1039, HSKIP, FIL_CODE);
self.primitive(1040, HSKIP, FILL_CODE);
self.primitive(1041, HSKIP, SS_CODE);
self.primitive(1042, HSKIP, FIL_NEG_CODE);
self.primitive(1043, VSKIP, SKIP_CODE);
self.primitive(1044, VSKIP, FIL_CODE);
self.primitive(1045, VSKIP, FILL_CODE);
self.primitive(1046, VSKIP, SS_CODE);
self.primitive(1047, VSKIP, FIL_NEG_CODE);
self.primitive(337, MSKIP, MSKIP_CODE);
self.primitive(341, KERN, EXPLICIT);
self.primitive(345, MKERN, MU_GLUE);
self.primitive(1065, HMOVE, 1);
self.primitive(1066, HMOVE, 0);
self.primitive(1067, VMOVE, 1);
self.primitive(1068, VMOVE, 0);
self.primitive(414, MAKE_BOX, BOX_CODE);
self.primitive(1069, MAKE_BOX, COPY_CODE);
self.primitive(1070, MAKE_BOX, LAST_BOX_CODE);
self.primitive(977, MAKE_BOX, VSPLIT_CODE);
self.primitive(1071, MAKE_BOX, VTOP_CODE);
self.primitive(979, MAKE_BOX, VTOP_CODE + VMODE);
self.primitive(1072, MAKE_BOX, VTOP_CODE + HMODE);
self.primitive(1073, LEADER_SHIP, A_LEADERS - 1);
self.primitive(1074, LEADER_SHIP, A_LEADERS);
self.primitive(1075, LEADER_SHIP, C_LEADERS);
self.primitive(1076, LEADER_SHIP, X_LEADERS);
self.primitive(1092, START_PAR, 1);
self.primitive(1093, START_PAR, 0);
self.primitive(1102, REMOVE_ITEM, PENALTY_NODE);
self.primitive(1103, REMOVE_ITEM, KERN_NODE);
self.primitive(1104, REMOVE_ITEM, GLUE_NODE);
self.primitive(1105, UN_HBOX, BOX_CODE);
self.primitive(1106, UN_HBOX, COPY_CODE);
self.primitive(1107, UN_VBOX, BOX_CODE);
self.primitive(1108, UN_VBOX, COPY_CODE);
self.primitive(45, DISCRETIONARY, 1);
self.primitive(354, DISCRETIONARY, 0);
self.primitive(1139, EQ_NO, 0);
self.primitive(1140, EQ_NO, 1);
self.primitive(877, MATH_COMP, ORD_NOAD);
self.primitive(878, MATH_COMP, OP_NOAD);
self.primitive(879, MATH_COMP, BIN_NOAD);
self.primitive(880, MATH_COMP, REL_NOAD);
self.primitive(881, MATH_COMP, OPEN_NOAD);
self.primitive(882, MATH_COMP, CLOSE_NOAD);
self.primitive(883, MATH_COMP, PUNCT_NOAD);
self.primitive(884, MATH_COMP, INNER_NOAD);
self.primitive(886, MATH_COMP, UNDER_NOAD);
self.primitive(885, MATH_COMP, OVER_NOAD);
self.primitive(1141, LIMIT_SWITCH, NORMAL);
self.primitive(890, LIMIT_SWITCH, LIMITS);
self.primitive(891, LIMIT_SWITCH, NO_LIMITS);
self.primitive(872, MATH_STYLE, DISPLAY_STYLE);
self.primitive(873, MATH_STYLE, TEXT_STYLE);
self.primitive(874, MATH_STYLE, SCRIPT_STYLE);
self.primitive(875, MATH_STYLE, SCRIPT_SCRIPT_STYLE);
self.primitive(1159, ABOVE, ABOVE_CODE);
self.primitive(1160, ABOVE, OVER_CODE);
self.primitive(1161, ABOVE, ATOP_CODE);
self.primitive(1162, ABOVE, DELIMITED_CODE + ABOVE_CODE);
self.primitive(1163, ABOVE, DELIMITED_CODE + OVER_CODE);
self.primitive(1164, ABOVE, DELIMITED_CODE + ATOP_CODE);
self.primitive(887, LEFT_RIGHT, LEFT_NOAD);
self.primitive(888, LEFT_RIGHT, RIGHT_NOAD);
self.hash[(FROZEN_RIGHT - HASH_BASE) as usize].set_rh(888);
let t25 = (FROZEN_RIGHT - ACTIVE_BASE) as usize;
let t26 = self.eqtb[(self.cur_val - ACTIVE_BASE) as usize];
self.eqtb[t25] = t26;
self.primitive(1184, PREFIX, 1);
self.primitive(1185, PREFIX, 2);
self.primitive(1186, PREFIX, 4);
self.primitive(1187, DEF, 0);
self.primitive(1188, DEF, 1);
self.primitive(1189, DEF, 2);
self.primitive(1190, DEF, 3);
self.primitive(1207, LET, NORMAL);
self.primitive(1208, LET, NORMAL + 1);
self.primitive(1209, SHORTHAND_DEF, CHAR_DEF_CODE);
self.primitive(1210, SHORTHAND_DEF, MATH_CHAR_DEF_CODE);
self.primitive(1211, SHORTHAND_DEF, COUNT_DEF_CODE);
self.primitive(1212, SHORTHAND_DEF, DIMEN_DEF_CODE);
self.primitive(1213, SHORTHAND_DEF, SKIP_DEF_CODE);
self.primitive(1214, SHORTHAND_DEF, MU_SKIP_DEF_CODE);
self.primitive(1215, SHORTHAND_DEF, TOKS_DEF_CODE);
self.primitive(420, DEF_CODE, CAT_CODE_BASE);
self.primitive(424, DEF_CODE, MATH_CODE_BASE);
self.primitive(421, DEF_CODE, LC_CODE_BASE);
self.primitive(422, DEF_CODE, UC_CODE_BASE);
self.primitive(423, DEF_CODE, SF_CODE_BASE);
self.primitive(481, DEF_CODE, DEL_CODE_BASE);
self.primitive(417, DEF_FAMILY, MATH_FONT_BASE);
self.primitive(418, DEF_FAMILY, MATH_FONT_BASE + SCRIPT_SIZE);
self.primitive(419, DEF_FAMILY, MATH_FONT_BASE + SCRIPT_SCRIPT_SIZE);
self.primitive(953, HYPH_DATA, 0);
self.primitive(965, HYPH_DATA, 1);
self.primitive(1233, ASSIGN_FONT_INT, 0);
self.primitive(1234, ASSIGN_FONT_INT, 1);
self.primitive(275, SET_INTERACTION, BATCH_MODE);
self.primitive(276, SET_INTERACTION, NONSTOP_MODE);
self.primitive(277, SET_INTERACTION, SCROLL_MODE);
self.primitive(1243, SET_INTERACTION, ERROR_STOP_MODE);
self.primitive(1244, IN_STREAM, 1);
self.primitive(1245, IN_STREAM, 0);
self.primitive(1246, MESSAGE, 0);
self.primitive(1247, MESSAGE, 1);
self.primitive(1253, CASE_SHIFT, LC_CODE_BASE);
self.primitive(1254, CASE_SHIFT, UC_CODE_BASE);
self.primitive(1255, XRAY, SHOW_CODE);
self.primitive(1256, XRAY, SHOW_BOX_CODE);
self.primitive(1257, XRAY, SHOW_THE_CODE);
self.primitive(1258, XRAY, SHOW_LISTS_CODE);
self.primitive(1299, EXTENSION, OPEN_NODE);
self.primitive(603, EXTENSION, WRITE_NODE);
self.write_loc = self.cur_val;
self.primitive(1300, EXTENSION, CLOSE_NODE);
self.primitive(1301, EXTENSION, SPECIAL_NODE);
self.primitive(1302, EXTENSION, IMMEDIATE_CODE);
self.primitive(1303, EXTENSION, SET_LANGUAGE_CODE);
self.no_new_control_sequence = true;
}

pub fn run(&mut self) {
self.history = FATAL_ERROR_STOP;
'final_end_on1: {
'start_of_tex_on1: {
if self.ready_already == 314159 {
break 'start_of_tex_on1;
}
self.bad = 0;
if (self.size.half_error_line < 30) || (self.size.half_error_line > (self.size.error_line - 15)) {
self.bad = 1;
}
if self.size.max_print_line < 60 {
self.bad = 2;
}
if (self.size.dvi_buf_size % 8) != 0 {
self.bad = 3;
}
if (self.size.mem_bot + 1100) > self.size.mem_top {
self.bad = 4;
}
if HASH_PRIME > HASH_SIZE {
self.bad = 5;
}
if self.size.max_in_open >= 128 {
self.bad = 6;
}
if self.size.mem_top < (256 + 11) {
self.bad = 7;
}
if (self.size.mem_min != self.size.mem_bot) || (self.size.mem_max != self.size.mem_top) {
self.bad = 10;
}
if (self.size.mem_min > self.size.mem_bot) || (self.size.mem_max < self.size.mem_top) {
self.bad = 10;
}
if (MIN_QUARTERWORD > 0) || (MAX_QUARTERWORD < 127) {
self.bad = 11;
}
if (0 > 0) || (268435455 < 32767) {
self.bad = 12;
}
if (MIN_QUARTERWORD < 0) || (MAX_QUARTERWORD > 268435455) {
self.bad = 13;
}
if ((self.size.mem_min < 0) || (self.size.mem_max >= 268435455)) || ((self.size.mem_bot - self.size.mem_min) > (268435455 + 1)) {
self.bad = 14;
}
if self.size.font_max > 65535 {
self.bad = 15;
}
if (self.size.save_size > 268435455) || (self.size.max_strings > 268435455) {
self.bad = 17;
}
if self.size.buf_size > 268435455 {
self.bad = 18;
}
if (MAX_QUARTERWORD - MIN_QUARTERWORD) < 255 {
self.bad = 19;
}
if (4095 + UNDEFINED_CONTROL_SEQUENCE) > 268435455 {
self.bad = 21;
}
if FORMAT_DEFAULT_LENGTH > FILE_NAME_SIZE {
self.bad = 31;
}
if (2 * 268435455) < (self.size.mem_top - self.size.mem_min) {
self.bad = 41;
}
if self.bad > 0 {
self.write_text(Stream::TermOut, "Ouch---my internal constants have been clobbered!");
self.write_text(Stream::TermOut, "---case ");
self.write_int(Stream::TermOut, self.bad);
self.write_byte(Stream::TermOut, b'\n');
break 'final_end_on1;
}
self.initialize();
if !self.get_strings_started() {
break 'final_end_on1;
}
self.init_prim();
self.init_str_ptr = self.str_ptr;
self.init_pool_ptr = self.pool_ptr;
self.fix_date_and_time();
self.ready_already = 314159;
}
self.selector = TERM_ONLY;
self.tally = 0;
self.term_offset = 0;
self.file_offset = 0;
self.write_text(Stream::TermOut, "This is e-TeX, Version 3.141592653");
self.write_text(Stream::TermOut, "-2.6");
if self.format_ident == 0 {
self.write_text(Stream::TermOut, " (no format preloaded)");
self.write_byte(Stream::TermOut, b'\n');
} else {
self.slow_print(self.format_ident);
self.print_ln();
}
self.flush_terminal();
self.job_name = 0;
self.name_in_progress = false;
self.log_opened = false;
self.output_file_name = 0;
self.input_ptr = 0;
self.max_in_stack = 0;
self.in_open = 0;
self.open_parens = 0;
self.max_buf_stack = 0;
self.grp_stack[0] = 0;
self.if_stack[0] = 0;
self.param_ptr = 0;
self.max_param_stack = 0;
self.first = self.size.buf_size;
loop {
let t4 = self.first as usize;
let t5 = (0) as u8;
self.buffer[t4] = t5;
self.first = self.first - 1;
if self.first == 0 { break; } }
self.scanner_status = NORMAL;
self.warning_index = 0;
self.first = 1;
self.cur_input.state_field = NEW_LINE;
self.cur_input.start_field = 1;
self.cur_input.index_field = 0;
self.line = 0;
self.cur_input.name_field = 0;
self.force_eof = false;
self.align_state = 1000000;
if !self.init_terminal() {
break 'final_end_on1;
}
self.cur_input.limit_field = self.last;
self.first = self.last + 1;
if (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 42) && (self.format_ident == 1271) {
self.no_new_control_sequence = false;
self.primitive(1309, LAST_ITEM, LAST_NODE_TYPE_CODE);
self.primitive(1310, LAST_ITEM, ETEX_VERSION_CODE);
self.primitive(750, CONVERT, ETEX_REVISION_CODE);
self.primitive(1312, ASSIGN_TOKS, EVERY_EOF_LOC);
self.primitive(1313, ASSIGN_INT, INT_BASE + TRACING_ASSIGNS_CODE);
self.primitive(1314, ASSIGN_INT, INT_BASE + TRACING_GROUPS_CODE);
self.primitive(1315, ASSIGN_INT, INT_BASE + TRACING_IFS_CODE);
self.primitive(1316, ASSIGN_INT, INT_BASE + TRACING_SCAN_TOKENS_CODE);
self.primitive(1317, ASSIGN_INT, INT_BASE + TRACING_NESTING_CODE);
self.primitive(1318, ASSIGN_INT, INT_BASE + PRE_DISPLAY_DIRECTION_CODE);
self.primitive(1319, ASSIGN_INT, INT_BASE + LAST_LINE_FIT_CODE);
self.primitive(1320, ASSIGN_INT, INT_BASE + SAVING_VDISCARDS_CODE);
self.primitive(1321, ASSIGN_INT, INT_BASE + SAVING_HYPH_CODES_CODE);
self.primitive(1335, LAST_ITEM, CURRENT_GROUP_LEVEL_CODE);
self.primitive(1336, LAST_ITEM, CURRENT_GROUP_TYPE_CODE);
self.primitive(1337, LAST_ITEM, CURRENT_IF_LEVEL_CODE);
self.primitive(1338, LAST_ITEM, CURRENT_IF_TYPE_CODE);
self.primitive(1339, LAST_ITEM, CURRENT_IF_BRANCH_CODE);
self.primitive(1340, LAST_ITEM, FONT_CHAR_WD_CODE);
self.primitive(1341, LAST_ITEM, FONT_CHAR_HT_CODE);
self.primitive(1342, LAST_ITEM, FONT_CHAR_DP_CODE);
self.primitive(1343, LAST_ITEM, FONT_CHAR_IC_CODE);
self.primitive(1344, LAST_ITEM, PAR_SHAPE_LENGTH_CODE);
self.primitive(1345, LAST_ITEM, PAR_SHAPE_INDENT_CODE);
self.primitive(1346, LAST_ITEM, PAR_SHAPE_DIMEN_CODE);
self.primitive(1347, XRAY, SHOW_GROUPS);
self.primitive(1349, XRAY, SHOW_TOKENS);
self.primitive(1350, THE, 1);
self.primitive(1351, THE, SHOW_TOKENS);
self.primitive(1352, XRAY, SHOW_IFS);
self.primitive(1356, SET_PAGE_INT, 2);
self.primitive(889, LEFT_RIGHT, 1);
self.primitive(1360, ASSIGN_INT, ETEX_STATE_BASE + TEXXET_CODE);
self.primitive(1361, VALIGN, BEGIN_L_CODE);
self.primitive(1362, VALIGN, END_L_CODE);
self.primitive(1363, VALIGN, BEGIN_R_CODE);
self.primitive(1364, VALIGN, END_R_CODE);
self.primitive(1373, INPUT, 2);
self.primitive(1375, READ_TO_CS, 1);
self.primitive(784, EXPAND_AFTER, 1);
self.primitive(1376, IF_TEST, IF_DEF_CODE);
self.primitive(1377, IF_TEST, IF_CS_CODE);
self.primitive(1378, IF_TEST, IF_FONT_CHAR_CODE);
self.primitive(1198, PREFIX, 8);
self.primitive(1384, LAST_ITEM, (ETEX_EXPR - INT_VAL) + INT_VAL);
self.primitive(1385, LAST_ITEM, (ETEX_EXPR - INT_VAL) + DIMEN_VAL);
self.primitive(1386, LAST_ITEM, (ETEX_EXPR - INT_VAL) + GLUE_VAL);
self.primitive(1387, LAST_ITEM, (ETEX_EXPR - INT_VAL) + MU_VAL);
self.primitive(1392, LAST_ITEM, GLUE_STRETCH_ORDER_CODE);
self.primitive(1393, LAST_ITEM, GLUE_SHRINK_ORDER_CODE);
self.primitive(1394, LAST_ITEM, GLUE_STRETCH_CODE);
self.primitive(1395, LAST_ITEM, GLUE_SHRINK_CODE);
self.primitive(1396, LAST_ITEM, MU_TO_GLUE_CODE);
self.primitive(1397, LAST_ITEM, GLUE_TO_MU_CODE);
self.primitive(1398, MARK, 5);
self.primitive(1399, TOP_BOT_MARK, TOP_MARK_CODE + 5);
self.primitive(1400, TOP_BOT_MARK, FIRST_MARK_CODE + 5);
self.primitive(1401, TOP_BOT_MARK, BOT_MARK_CODE + 5);
self.primitive(1402, TOP_BOT_MARK, SPLIT_FIRST_MARK_CODE + 5);
self.primitive(1403, TOP_BOT_MARK, SPLIT_BOT_MARK_CODE + 5);
self.primitive(1407, UN_VBOX, LAST_BOX_CODE);
self.primitive(1408, UN_VBOX, VSPLIT_CODE);
self.primitive(1409, SET_SHAPE, INTER_LINE_PENALTIES_LOC);
self.primitive(1410, SET_SHAPE, CLUB_PENALTIES_LOC);
self.primitive(1411, SET_SHAPE, WIDOW_PENALTIES_LOC);
self.primitive(1412, SET_SHAPE, DISPLAY_WIDOW_PENALTIES_LOC);
if self.ltx_on {
self.ltx_primitives();
}
self.cur_input.loc_field = self.cur_input.loc_field + 1;
self.etex_mode = 1;
self.max_reg_num = 32767;
self.max_reg_help_line = 1404;
}
if !self.no_new_control_sequence {
self.no_new_control_sequence = true;
} else {
if (self.format_ident == 0) || (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 38) {
if self.format_ident != 0 {
self.initialize();
}
if !self.open_fmt_file() {
break 'final_end_on1;
}
if !self.load_fmt_file() {
self.w_close(Stream::FmtFile);
break 'final_end_on1;
}
self.w_close(Stream::FmtFile);
while (self.cur_input.loc_field < self.cur_input.limit_field) && (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 32) {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
}
}
if self.etex_mode == 1 {
self.write_text(Stream::TermOut, "entering extended mode");
self.write_byte(Stream::TermOut, b'\n');
}
if (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() < 0) || (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int() > 255) {
self.cur_input.limit_field = self.cur_input.limit_field - 1;
} else {
let t6 = self.cur_input.limit_field as usize;
let t7 = (self.eqtb[(INT_BASE + END_LINE_CHAR_CODE - ACTIVE_BASE) as usize].int()) as u8;
self.buffer[t6] = t7;
}
self.fix_date_and_time();
self.magic_offset = self.str_start[MATH_SPACING as usize] - (9 * ORD_NOAD);
if self.interaction == BATCH_MODE {
self.selector = NO_PRINT;
} else {
self.selector = TERM_ONLY;
}
if (self.cur_input.loc_field < self.cur_input.limit_field) && (self.eqtb[(CAT_CODE_BASE + i32::from(self.buffer[self.cur_input.loc_field as usize]) - ACTIVE_BASE) as usize].rh() != ESCAPE) {
self.start_input();
}
self.history = SPOTLESS;
self.main_control();
self.final_cleanup();
self.close_files_and_terminate();
}
self.ready_already = 0;
}
}

/// The strings that Tangle would have put in the pool file, from number 256.
pub const POOL: &[&str] = &[
".6",
"buffer size",
"pool size",
"number of strings",
"???",
"m2d5c2l5x2v5i",
"End of file on the terminal!",
"! ",
"(That makes 100 errors; please try again.)",
"? ",
"You want to edit file ",
" at line ",
"Type <return> to proceed, S to scroll future error messages,",
"R to run without stopping, Q to run quietly,",
"I to insert something, ",
"E to edit your file,",
"1 or ... or 9 to ignore the next 1 to 9 tokens of input,",
"H for help, X to quit.",
"OK, entering ",
"batchmode",
"nonstopmode",
"scrollmode",
"...",
"insert>",
"I have just deleted some text, as you asked.",
"You can now delete more, or insert, or whatever.",
"Sorry, I don't know how to help in this situation.",
"Maybe you should try asking a human?",
"Sorry, I already gave what help I could...",
"An error might have occurred before I noticed any problems.",
"``If all else fails, read the instructions.''",
" (",
"Emergency stop",
"TeX capacity exceeded, sorry [",
"If you really absolutely need more capacity,",
"you can ask a wizard to enlarge me.",
"This can't happen (",
"I'm broken. Please show this to someone who can fix can fix",
"I can't go on meeting you like this",
"One of your faux pas seems to have wounded me deeply...",
"in fact, I'm barely conscious. Please fix it and try again.",
"Interruption",
"You rang?",
"Try to insert an instruction for me (e.g., `I\\showlists'),",
"unless you just want to quit by typing `X'.",
"main memory size",
"AVAIL list clobbered at ",
"Double-AVAIL list clobbered at ",
"Doubly free location at ",
"Bad flag at ",
"New busy locs:",
"LINK(",
"INFO(",
"[]",
"CLOBBERED.",
"foul",
"fil",
" plus ",
" minus ",
" []",
"Bad link, display aborted.",
"etc.",
"Unknown node type!",
"unset",
"box(",
")x",
", shifted ",
" columns)",
", stretch ",
", shrink ",
", glue set ",
"- ",
"?.?",
"< -",
"rule(",
"insert",
", natural size ",
"; split(",
"); float cost ",
"glue",
"nonscript",
"mskip",
"mu",
"",
"leaders ",
"kern",
" (for accent)",
" (left margin)",
" (right margin)",
"mkern",
"end",
"begin",
"math",
"on",
"off",
", surrounded ",
" (ligature ",
"penalty ",
"discretionary",
" replacing ",
"mark",
"vadjust",
"flushing",
"copying",
"vertical",
"horizontal",
"display math",
"no",
"internal vertical",
"restricted horizontal",
" mode",
"semantic nest size",
"### ",
" entered at line ",
" (language",
":hyphenmin",
" (\\output routine)",
"### recent contributions:",
"prevdepth ",
"ignored",
", prevgraf ",
" line",
"spacefactor ",
", current language ",
"this will begin denominator of:",
"lineskip",
"baselineskip",
"parskip",
"abovedisplayskip",
"belowdisplayskip",
"abovedisplayshortskip",
"belowdisplayshortskip",
"leftskip",
"rightskip",
"topskip",
"splittopskip",
"tabskip",
"spaceskip",
"xspaceskip",
"parfillskip",
"thinmuskip",
"medmuskip",
"thickmuskip",
"[unknown glue parameter!]",
"skip",
"muskip",
"pt",
"output",
"everypar",
"everymath",
"everydisplay",
"everyhbox",
"everyvbox",
"everyjob",
"everycr",
"errhelp",
"toks",
"ETC.",
"box",
"void",
"current font",
"textfont",
"scriptfont",
"scriptscriptfont",
"catcode",
"lccode",
"uccode",
"sfcode",
"mathcode",
"pretolerance",
"tolerance",
"linepenalty",
"hyphenpenalty",
"exhyphenpenalty",
"clubpenalty",
"widowpenalty",
"displaywidowpenalty",
"brokenpenalty",
"binoppenalty",
"relpenalty",
"predisplaypenalty",
"postdisplaypenalty",
"interlinepenalty",
"doublehyphendemerits",
"finalhyphendemerits",
"adjdemerits",
"mag",
"delimiterfactor",
"looseness",
"time",
"day",
"month",
"year",
"showboxbreadth",
"showboxdepth",
"hbadness",
"vbadness",
"pausing",
"tracingonline",
"tracingmacros",
"tracingstats",
"tracingparagraphs",
"tracingpages",
"tracingoutput",
"tracinglostchars",
"tracingcommands",
"tracingrestores",
"uchyph",
"outputpenalty",
"maxdeadcycles",
"hangafter",
"floatingpenalty",
"globaldefs",
"fam",
"escapechar",
"defaulthyphenchar",
"defaultskewchar",
"endlinechar",
"newlinechar",
"language",
"lefthyphenmin",
"righthyphenmin",
"holdinginserts",
"errorcontextlines",
"count",
"delcode",
"parindent",
"mathsurround",
"lineskiplimit",
"hsize",
"vsize",
"maxdepth",
"splitmaxdepth",
"boxmaxdepth",
"hfuzz",
"vfuzz",
"delimitershortfall",
"nulldelimiterspace",
"scriptspace",
"predisplaysize",
"displaywidth",
"displayindent",
"overfullrule",
"hangindent",
"hoffset",
"voffset",
"emergencystretch",
"dimen",
"EQUIV(",
"notexpanded:",
"hash size",
"csname",
"endcsname",
"IMPOSSIBLE.",
"NONEXISTENT.",
"accent",
"advance",
"afterassignment",
"aftergroup",
"begingroup",
"char",
"delimiter",
"divide",
"endgroup",
"expandafter",
"font",
"fontdimen",
"halign",
"hrule",
"ignorespaces",
"mathaccent",
"mathchar",
"mathchoice",
"multiply",
"noalign",
"noboundary",
"noexpand",
"omit",
"parshape",
"penalty",
"prevgraf",
"radical",
"read",
"relax",
"setbox",
"the",
"valign",
"vcenter",
"vrule",
"save size",
"grouping levels",
"reassigning",
"changing",
"into",
"globally changing",
"curlevel",
"retaining",
"restoring",
"SAVE(",
"Incompatible magnification (",
");",
" the previous value will be retained",
"I can handle only one magnification ratio per job. So I've",
"reverted to the magnification you used earlier on this run.",
"Illegal magnification has been changed to 1000",
"The magnification ratio must be between 1 and 32768.",
"BAD.",
"->",
"begin-group character ",
"end-group character ",
"math shift character ",
"macro parameter character ",
"superscript character ",
"subscript character ",
"end of alignment template",
"blank space ",
"the letter ",
"the character ",
"[unknown command code!]",
": ",
"(level ",
"Runaway ",
"definition",
"argument",
"preamble",
"text",
"<*>",
"<insert> ",
"<read ",
"l.",
"<argument> ",
"<template> ",
"<recently read> ",
"<to be read again> ",
"<inserted text> ",
"<output> ",
"<everypar> ",
"<everymath> ",
"<everydisplay> ",
"<everyhbox> ",
"<everyvbox> ",
"<everyjob> ",
"<everycr> ",
"<mark> ",
"<everyeof> ",
"<write> ",
"input stack size",
"write",
"(interwoven alignment preambles are not allowed)",
"text input levels",
"par",
"Incomplete ",
"; all text was ignored after line ",
"A forbidden control sequence occurred in skipped text.",
"This kind of error happens when you say `\\if...' and forget",
"the matching `\\fi'. I've inserted a `\\fi'; this might work.",
"The file ended while I was skipping conditional text.",
"File ended",
"Forbidden control sequence found",
" while scanning ",
" of ",
"I suspect you have forgotten a `}', causing me",
"to read past where you wanted me to stop.",
"I'll try to recover; but if the error is serious,",
"you'd better type `E' or `X' now and fix your file.",
"use",
"Text line contains an invalid character",
"A funny symbol that I can't read has just been input.",
"Continue, and I'll forget that it ever happened.",
"(Please type a command or say `\\end')",
"*** (job aborted, no legal \\end found)",
"=>",
"Undefined control sequence",
"The control sequence at the end of the top line",
"of your error message was never \\def'ed. If you have",
"misspelled it (e.g., `\\hobx'), type `I' and the correct",
"spelling (e.g., `I\\hbox'). Otherwise just continue,",
"and I'll forget about whatever was undefined.",
"Missing ",
" inserted",
"The control sequence marked <to be read again> should",
"not appear between \\csname and \\endcsname.",
"input",
"endinput",
"topmark",
"firstmark",
"botmark",
"splitfirstmark",
"splitbotmark",
"parameter stack size",
"Argument of ",
" has an extra }",
"I've run across a `}' that doesn't seem to match anything.",
"For example, `\\def\\a#1{...}' and `\\a}' would produce",
"this error. If you simply proceed now, the `\\par' that",
"I've just inserted will cause me to report a runaway",
"argument that might be the root of the problem. But if",
"your `}' was spurious, just type `2' and it will go away.",
"Paragraph ended before ",
" was complete",
"I suspect you've forgotten a `}', causing me to apply this",
"control sequence to too much text. How can we recover?",
"My plan is to forget the whole thing and hope for the best.",
"Use of ",
" doesn't match its definition",
"If you say, e.g., `\\def\\a1{...}', then you must always",
"put `1' after `\\a', since control sequence names are",
"made up of letters only. The macro here has not been",
"followed by the required stuff, so I'm ignoring it.",
"<-",
"Missing { inserted",
"A left brace was mandatory here, so I've put one in.",
"You might want to delete and/or insert some corrections",
"so that I will find a matching right brace soon.",
"(If you're confused by all this, try typing `I}' now.)",
"Incompatible glue units",
"I'm going to assume that 1mu=1pt when they're mixed.",
"Missing number, treated as zero",
"A number should have been here; I inserted `0'.",
"(If you can't figure out why I needed to see a number,",
"look up `weird error' in the index to The TeXbook.)",
"spacefactor",
"prevdepth",
"deadcycles",
"insertpenalties",
"wd",
"ht",
"dp",
"lastpenalty",
"lastkern",
"lastskip",
"inputlineno",
"badness",
"Improper ",
"You can refer to \\spacefactor only in horizontal mode;",
"you can refer to \\prevdepth only in vertical mode; and",
"neither of these is meaningful inside \\write. So",
"I'm forgetting what you said and using zero instead.",
"You can't use `",
"' after ",
"Bad register code",
"A register number must be between 0 and 255.",
"I changed this one to zero.",
"Bad character code",
"A character number must be between 0 and 255.",
"Bad number",
"Since I expected to read a number between 0 and 15,",
"Bad mathchar",
"A mathchar number must be between 0 and 32767.",
"Bad delimiter code",
"A numeric delimiter code must be between 0 and 2^{27}-1.",
"Improper alphabetic constant",
"A one-character control sequence belongs after a ` mark.",
"So I'm essentially inserting \\0 here.",
"Number too big",
"I can only go up to 2147483647='17777777777=\"7FFFFFFF,",
"so I'm using that number instead of yours.",
"true",
"Illegal unit of measure (",
"replaced by filll)",
"I dddon't go any higher than filll.",
"em",
"ex",
"mu inserted)",
"The unit of measurement in math glue must be mu.",
"To recover gracefully from this error, it's best to",
"delete the erroneous units; e.g., type `2' to delete",
"two letters. (See Chapter 27 of The TeXbook.)",
"in",
"pc",
"cm",
"mm",
"bp",
"dd",
"cc",
"sp",
"pt inserted)",
"Dimensions can be in units of em, ex, in, pt, pc,",
"cm, mm, dd, cc, bp, or sp; but yours is a new one!",
"I'll assume that you meant to say pt, for printer's points.",
"Dimension too large",
"I can't work with sizes bigger than about 19 feet.",
"Continue and I'll use the largest value I can.",
"plus",
"minus",
"width",
"height",
"depth",
"number",
"romannumeral",
"string",
"meaning",
"fontname",
"jobname",
"eTeXrevision",
" at ",
"Where was the left brace? You said something like `\\def\\a}',",
"which I'm going to interpret as `\\def\\a{}'.",
"You already have nine parameters",
"I'm going to ignore the # sign you just used,",
"as well as the token that followed it.",
"Parameters must be numbered consecutively",
"I've inserted the digit you should have used after the #.",
"Type `1' to delete what you did use.",
"Illegal parameter number in definition of ",
"You meant to type ## instead of #, right?",
"Or maybe a } was forgotten somewhere earlier, and things",
"are all screwed up? I'm going to assume that you meant ##.",
"*** (cannot \\read from terminal in nonstop modes)",
"File ended within ",
"This \\read has unbalanced braces.",
"if",
"ifcat",
"ifnum",
"ifdim",
"ifodd",
"ifvmode",
"ifhmode",
"ifmmode",
"ifinner",
"ifvoid",
"ifhbox",
"ifvbox",
"ifx",
"ifeof",
"iftrue",
"iffalse",
"ifcase",
"unless",
"fi",
"or",
"else",
"Extra ",
"I'm ignoring this; it doesn't match any \\if.",
"{true}",
"{false}",
"Missing = inserted for ",
"I was expecting to see `<', `=', or `>'. Didn't.",
"{case ",
"TeXinputs:",
"TeXfonts:",
".fmt",
"input file name",
"I can't find file `",
"I can't write on file `",
"'.",
".tex",
"Please type another ",
"*** (job aborted, file error in nonstop mode)",
".dvi",
"file name for output",
"texput",
".log",
"**",
"transcript file name",
"  ",
"nullfont",
"Font ",
" scaled ",
" not loadable: Bad metric (TFM) file",
" not loadable: Metric (TFM) file not found",
"I wasn't able to read the size data for this font,",
"so I will ignore the font specification.",
"[Wizards can fix TFM files using TFtoPL/PLtoTF.]",
"You might try inserting a different font spec;",
"e.g., type `I\\font<same font id>=<substitute font name>'.",
".tfm",
" not loaded: Not enough room left",
"I'm afraid I won't be able to make use of this font,",
"because my memory for character-size data is too small.",
"If you're really stuck, ask a wizard to enlarge me.",
"Or maybe try `I\\font<same font id>=<name of loaded font>'.",
"Missing font identifier",
"I was looking for a control sequence whose",
"current meaning has been defined by \\font.",
" has only ",
" fontdimen parameters",
"To increase the number of font parameters, you must",
"use \\fontdimen immediately after the \\font is loaded.",
"font memory",
"Missing character: There is no ",
" in font ",
" TeX output ",
"vlistout",
"Completed box being shipped out",
"Memory usage before: ",
" after: ",
"; still untouched: ",
"Huge page cannot be shipped out",
"The page just created is more than 18 feet tall or",
"more than 18 feet wide, so I suspect something went wrong.",
"The following box has been deleted:",
"No pages of output.",
"Output written on ",
" page",
", ",
" bytes).",
"to",
"spread",
"Underfull",
"Loose",
" \\hbox (badness ",
") has occurred while \\output is active",
") in paragraph at lines ",
") in alignment at lines ",
"--",
") detected at line ",
"Overfull \\hbox (",
"pt too wide",
"Tight \\hbox (badness ",
"vpack",
" \\vbox (badness ",
"Overfull \\vbox (",
"pt too high",
"Tight \\vbox (badness ",
"{}",
"displaystyle",
"textstyle",
"scriptstyle",
"scriptscriptstyle",
"Unknown style!",
"mathord",
"mathop",
"mathbin",
"mathrel",
"mathopen",
"mathclose",
"mathpunct",
"mathinner",
"overline",
"underline",
"left",
"right",
"middle",
"limits",
"nolimits",
"fraction, thickness ",
"= default",
", left-delimiter ",
", right-delimiter ",
" is undefined (character ",
"Somewhere in the math formula just ended, you used the",
"stated character from an undefined font family. For example,",
"plain TeX doesn't allow \\it or \\sl in subscripts. Proceed,",
"and I'll try to forget that I needed that character.",
"mlist1",
"mlist2",
"mlist3",
"0234000122*4000133**3**344*0400400*000000234000111*1111112341011",
"mlist4",
" inside $$'s",
"Displays can use special alignments (like \\eqalignno)",
"only if nothing but the alignment itself is between $$'s.",
"So I've deleted the formulas that preceded this alignment.",
"span",
"cr",
"crcr",
"endtemplate",
"alignment tab character ",
"Missing # inserted in alignment preamble",
"There should be exactly one # between &'s, when an",
"\\halign or \\valign is being set up. In this case you had",
"none, so I've put one in; maybe that will work.",
"Only one # is allowed per tab",
"more than one, so I'm ignoring all but the first.",
"endv",
"Extra alignment tab has been changed to ",
"You have given more \\span or & marks than there were",
"in the preamble to the \\halign or \\valign now in progress.",
"So I'll assume that you meant to type \\cr instead.",
"256 spans",
"align1",
"align0",
"Infinite glue shrinkage found in a paragraph",
"The paragraph just ended includes some glue that has",
"infinite shrinkability, e.g., `\\hskip 0pt minus 1fil'.",
"Such glue doesn't belong there---it allows a paragraph",
"of any length to fit on one line. But it's safe to proceed,",
"since the offensive shrinkability has been made finite.",
"disc1",
"disc2",
"@@",
": line ",
" t=",
" -> @@",
" via @@",
" b=",
" p=",
" d=",
"@firstpass",
"@secondpass",
"@emergencypass",
"paragraph",
"disc3",
"disc4",
"line breaking",
"HYPH(",
"hyphenation",
" will be flushed",
"Hyphenation exceptions must contain only letters",
"and hyphens. But continue; I'll forgive and forget.",
"Not a letter",
"Letters in \\hyphenation words must have \\lccode>0.",
"Proceed; I'll ignore the character I just read.",
"exception dictionary",
"pattern memory ops",
"pattern memory ops per language",
"pattern memory",
"Too late for ",
"patterns",
"All patterns must be given before typesetting begins.",
"Bad ",
"(See Appendix H.)",
"Nonletter",
"Duplicate pattern",
"pruning",
"vertbreak",
"Infinite glue shrinkage found in box being split",
"The box you are \\vsplitting contains some infinitely",
"shrinkable glue, e.g., `\\vss' or `\\vskip 0pt minus 1fil'.",
"Such glue doesn't belong there; but you can safely proceed,",
"vsplit",
" needs a ",
"vbox",
"The box you are trying to split is an \\hbox.",
"I can't split such a box, so I'll leave it alone.",
"pagegoal",
"pagetotal",
"pagestretch",
"pagefilstretch",
"pagefillstretch",
"pagefilllstretch",
"pageshrink",
"pagedepth",
"fill",
"filll",
"### current page:",
" (held over for next output)",
"total height ",
" goal height ",
" adds ",
", #",
" might split",
"%% goal height=",
", max depth=",
"Insertions can only be added to a vbox",
"Tut tut: You're trying to \\insert into a",
"\\box register that now contains an \\hbox.",
"Proceed, and I'll discard its present contents.",
"page",
"Infinite glue shrinkage found on current page",
"The page about to be output contains some infinitely",
" g=",
" c=",
"Infinite glue shrinkage inserted from ",
"The correction glue for page breaking with insertions",
"must have finite shrinkability. But you may proceed,",
"% split",
" to ",
"255 is not void",
"You shouldn't use \\box255 except in \\output routines.",
"Output loop---",
" consecutive dead cycles",
"I've concluded that your \\output is awry; it never does a",
"\\shipout, so I'm shipping \\box255 out myself. Next time",
"increase \\maxdeadcycles if you want me to be more patient!",
"Unbalanced output routine",
"Your sneaky output routine has problematic {'s and/or }'s.",
"I can't handle that very well; good luck.",
"Output routine didn't use all of ",
"Your \\output commands should empty \\box255,",
"e.g., by saying `\\shipout\\box255'.",
"Proceed; I'll discard its present contents.",
"Missing $ inserted",
"I've inserted a begin-math/end-math symbol since I think",
"you left one out. Proceed, with fingers crossed.",
"' in ",
"Sorry, but I'm not programmed to handle this case;",
"I'll just pretend that you didn't ask for it.",
"If you're in the wrong mode, you might be able to",
"return to the right one by typing `I}' or `I$' or `I\\par'.",
"dump",
"hskip",
"hfil",
"hfill",
"hss",
"hfilneg",
"vskip",
"vfil",
"vfill",
"vss",
"vfilneg",
"I've inserted something that you may have forgotten.",
"(See the <inserted text> above.)",
"With luck, this will get me unwedged. But if you",
"really didn't forget anything, try typing `2' now; then",
"my insertion and my current dilemma will both disappear.",
"right.",
"Things are pretty mixed up, but I think the worst is over.",
"Too many }'s",
"You've closed more groups than you opened.",
"Such booboos are generally harmless, so keep going.",
"rightbrace",
"Extra }, or forgotten ",
"I've deleted a group-closing symbol because it seems to be",
"spurious, as in `$x}$'. But perhaps the } is legitimate and",
"you forgot something else, as in `\\hbox{$x}'. In such cases",
"the way to recover is to insert both the forgotten and the",
"deleted material, e.g., by typing `I$}'.",
"moveleft",
"moveright",
"raise",
"lower",
"copy",
"lastbox",
"vtop",
"hbox",
"shipout",
"leaders",
"cleaders",
"xleaders",
"Leaders not followed by proper glue",
"You should say `\\leaders <box or rule><hskip or vskip>'.",
"I found the <box or rule>, but there's no suitable",
"<hskip or vskip>, so I'm ignoring these leaders.",
"tail1",
"Sorry; this \\lastbox will be void.",
"Sorry...I usually can't take things from the current page.",
"This \\lastbox will therefore be void.",
"Missing `to' inserted",
"I'm working on `\\vsplit<box number> to <dimen>';",
"will look for the <dimen> next.",
"A <box> was supposed to be here",
"I was expecting to see \\hbox or \\vbox or \\copy or \\box or",
"something like that. So you might find something missing in",
"your output. But keep trying; you can fix this later.",
"indent",
"noindent",
"' here except with leaders",
"To put a horizontal rule in an hbox or an alignment,",
"you should use \\leaders or \\hrulefill (see The TeXbook).",
"You can't ",
"I'm changing to \\insert0; box 255 is special.",
"Try `I\\vskip-\\lastskip' instead.",
"Try `I\\kern-\\lastkern' instead.",
"Perhaps you can make the output routine do it.",
"unpenalty",
"unkern",
"unskip",
"unhbox",
"unhcopy",
"unvbox",
"unvcopy",
"Incompatible list can't be unboxed",
"Sorry, Pandora. (You sneaky devil.)",
"I refuse to unbox an \\hbox in vertical mode or vice versa.",
"And I can't open any boxes in math mode.",
"Illegal math ",
"Sorry: The third part of a discretionary break must be",
"empty, in math formulas. I had to delete your third part.",
"Discretionary list is too long",
"Wow---I never thought anybody would tweak me here.",
"You can't seriously need such a huge discretionary list?",
"Improper discretionary list",
"Discretionary lists must contain only boxes and kerns.",
"The following discretionary sublist has been deleted:",
"Missing } inserted",
"I've put in what seems to be necessary to fix",
"the current column of the current alignment.",
"Try to go on, since this might almost work.",
"Misplaced ",
"I can't figure out why you would want to use a tab mark",
"here. If you just want an ampersand, the remedy is",
"simple: Just type `I\\&' now. But if some right brace",
"up above has ended a previous alignment prematurely,",
"you're probably due for more error messages, and you",
"might try typing `S' now just to see what is salvageable.",
"or \\cr or \\span just now. If something like a right brace",
"I expect to see \\noalign only after the \\cr of",
"an alignment. Proceed, and I'll ignore this case.",
"I expect to see \\omit only after tab marks or the \\cr of",
"I'm guessing that you meant to end an alignment here.",
"I'm ignoring this, since I wasn't doing a \\csname.",
"eqno",
"leqno",
"displaylimits",
"Limit controls must follow a math operator",
"I'm ignoring this misplaced \\limits or \\nolimits command.",
"Missing delimiter (. inserted)",
"I was expecting to see something like `(' or `\\{' or",
"`\\}' here. If you typed, e.g., `{' instead of `\\{', you",
"should probably delete the `{' by typing `1' now, so that",
"braces don't get unbalanced. Otherwise just proceed.",
"Acceptable delimiters are characters whose \\delcode is",
"nonnegative, or you can use `\\delimiter <delimiter code>'.",
"Please use ",
" for accents in math mode",
"I'm changing \\accent to \\mathaccent here; wish me luck.",
"(Accents are not the same in formulas as they are in text.)",
"Double superscript",
"I treat `x^1^2' essentially like `x^1{}^2'.",
"Double subscript",
"I treat `x_1_2' essentially like `x_1{}_2'.",
"above",
"over",
"atop",
"abovewithdelims",
"overwithdelims",
"atopwithdelims",
"Ambiguous; you need another { and }",
"I'm ignoring this fraction specification, since I don't",
"know whether a construction like `x \\over y \\over z'",
"means `{x \\over y} \\over z' or `x \\over {y \\over z}'.",
"I'm ignoring a \\middle that had no matching \\left.",
"I'm ignoring a \\right that had no matching \\left.",
"Math formula deleted: Insufficient symbol fonts",
"Sorry, but I can't typeset math unless \\textfont 2",
"and \\scriptfont 2 and \\scriptscriptfont 2 have all",
"the \\fontdimen values needed in math symbol fonts.",
"Math formula deleted: Insufficient extension fonts",
"Sorry, but I can't typeset math unless \\textfont 3",
"and \\scriptfont 3 and \\scriptscriptfont 3 have all",
"the \\fontdimen values needed in math extension fonts.",
"Display math should end with $$",
"The `$' that I just saw supposedly matches a previous `$$'.",
"So I shall assume that you typed `$$' both times.",
"display",
"Missing $$ inserted",
"long",
"outer",
"global",
"def",
"gdef",
"edef",
"xdef",
"prefix",
"You can't use a prefix with `",
"I'll pretend you didn't say \\long or \\outer or \\global.",
"I'll pretend you didn't say \\long or \\outer or \\global or \\protected.",
"' or `",
"I'll pretend you didn't say \\long or \\outer here.",
"I'll pretend you didn't say \\long or \\outer or \\protected here.",
"protected",
"' with `",
"Missing control sequence inserted",
"Please don't say `\\def cs{...}', say `\\def\\cs{...}'.",
"I've inserted an inaccessible control sequence so that your",
"definition will be completed without mixing me up too badly.",
"You can recover graciously from this error, if you're",
"careful; see exercise 27.2 in The TeXbook.",
"inaccessible",
"let",
"futurelet",
"chardef",
"mathchardef",
"countdef",
"dimendef",
"skipdef",
"muskipdef",
"toksdef",
"You should have said `\\read<number> to \\cs'.",
"I'm going to look for the \\cs now.",
"Invalid code (",
"), should be in the range 0..",
"), should be at most ",
"I'm going to use 0 instead of that illegal code value.",
"by",
"Arithmetic overflow",
"I can't carry out that multiplication or division,",
"since the result is out of range.",
"I'm forgetting what you said and not changing anything.",
"Sorry, \\setbox is not allowed after \\halign in a display,",
"or between \\accent and an accented character.",
"Bad space factor",
"I allow only values in the range 1..32767 here.",
"I allow only nonnegative values here.",
"Patterns can be loaded only by INITEX",
"hyphenchar",
"skewchar",
"FONT",
"at",
"scaled",
"Improper `at' size (",
"pt), replaced by 10pt",
"I can only handle fonts at positive sizes that are",
"less than 2048pt, so I've changed what you said to 10pt.",
"select font ",
"errorstopmode",
"openin",
"closein",
"message",
"errmessage",
"(That was another \\errmessage.)",
"This error message was generated by an \\errmessage",
"command, so I can't give any explicit help.",
"Pretend that you're Hercule Poirot: Examine all clues,",
"and deduce the truth by order and method.",
"lowercase",
"uppercase",
"show",
"showbox",
"showthe",
"showlists",
"This isn't an error message; I'm just \\showing something.",
"Type `I\\show...' to show more (e.g., \\show\\cs,",
"\\showthe\\count10, \\showbox255, \\showlists).",
"And type `I\\tracingonline=1\\show...' to show boxes and",
"lists on your terminal as well as in the transcript file.",
"> ",
"undefined",
"macro",
"outer endtemplate",
"> \\box",
"OK",
" (see the transcript file)",
" (INITEX)",
"You can't dump inside a group",
"`{...\\dump}' is a no-no.",
" strings of total length ",
" memory locations dumped; current usage is ",
" multiletter control sequences",
" words of font info for ",
" preloaded font",
"\\font",
" hyphenation exception",
"Hyphenation trie of length ",
" has ",
" op",
" out of ",
" for language ",
" (preloaded format=",
"format file name",
"Beginning to dump on file ",
"Transcript written on ",
" )",
"end occurred ",
"inside a group at level ",
"when ",
" on line ",
" was incomplete)",
"(see the transcript file for additional information)",
"(\\dump is performed only by INITEX)",
"debug # (-1 to exit):",
"openout",
"closeout",
"special",
"immediate",
"setlanguage",
" (hyphenmin ",
"endwrite",
"Unbalanced write command",
"On this page there's a \\write with fewer real {'s than }'s.",
"output file name",
"lastnodetype",
"eTeXversion",
"Sorry, this optional e-TeX feature has been disabled.",
"everyeof",
"tracingassigns",
"tracinggroups",
"tracingifs",
"tracingscantokens",
"tracingnesting",
"predisplaydirection",
"lastlinefit",
"savingvdiscards",
"savinghyphcodes",
"bottom level",
"semi ",
"simple",
"adjusted ",
"no ",
"align",
"disc",
" choice",
" shift",
" left",
" group (level ",
"leaving ",
"entering ",
"currentgrouplevel",
"currentgrouptype",
"currentiflevel",
"currentiftype",
"currentifbranch",
"fontcharwd",
"fontcharht",
"fontchardp",
"fontcharic",
"parshapelength",
"parshapeindent",
"parshapedimen",
"showgroups",
"align entry",
"showtokens",
"unexpanded",
"detokenize",
"showifs",
" entered on line ",
"no active conditionals",
"### level ",
"interactionmode",
"Bad interaction mode",
"Modes are 0=batch, 1=nonstop, 2=scroll, and",
"3=errorstop. Proceed, and I'll ignore this case.",
"TeXXeTstate",
"beginL",
"endL",
"beginR",
"endR",
", display",
"LR1",
"\\endL or \\endR problem (",
" missing, ",
" extra",
"LR2",
"LR3",
"LR4",
"scantokens",
"( ",
"readline",
"ifdefined",
"ifcsname",
"iffontchar",
"' before `",
"Warning: end of ",
" of a different file",
"Warning: end of file when ",
" is incomplete",
"numexpr",
"dimexpr",
"glueexpr",
"muexpr",
"expansion depth",
"I can't evaluate this expression,",
"Missing ) inserted for expression",
"I was expecting to see `+', `-', `*', `/', or `)'. Didn't.",
"gluestretchorder",
"glueshrinkorder",
"gluestretch",
"glueshrink",
"mutoglue",
"gluetomu",
"marks",
"topmarks",
"firstmarks",
"botmarks",
"splitfirstmarks",
"splitbotmarks",
"A register number must be between 0 and 32767.",
" s=",
" a=",
"pagediscards",
"splitdiscards",
"interlinepenalties",
"clubpenalties",
"widowpenalties",
"displaywidowpenalties",
];
