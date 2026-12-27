// Knuth's program, translated from WEB by translate.py. Do not edit: change the
// change file, or the translator, and run it again.
#![allow(unused_mut, unused_variables, unused_assignments, unused_labels, unused_parens, unused_braces)]
#![allow(unreachable_code, dead_code, unused_comparisons, clippy::all)]
use crate::metafont::*;

pub const START_OF_MF: i32 = 1;
pub const END_OF_MF: i32 = 9998;
pub const FINAL_END: i32 = 9999;
pub const MEM_MIN: i32 = 0;
pub const HASH_SIZE: i32 = 16384;
pub const HASH_PRIME: i32 = 13931;
pub const MAX_IN_OPEN: i32 = 25;
pub const PARAM_SIZE: i32 = 150;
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
pub const COMMON_ENDING: i32 = 50;
pub const FIRST_TEXT_CHAR: i32 = 0;
pub const LAST_TEXT_CHAR: i32 = 255;
pub const MAX_STR_REF: i32 = 127;
pub const NO_PRINT: i32 = 0;
pub const TERM_ONLY: i32 = 1;
pub const LOG_ONLY: i32 = 2;
pub const TERM_AND_LOG: i32 = 3;
pub const PSEUDO: i32 = 4;
pub const NEW_STRING: i32 = 5;
pub const MAX_SELECTOR: i32 = 5;
pub const BATCH_MODE: i32 = 0;
pub const NONSTOP_MODE: i32 = 1;
pub const SCROLL_MODE: i32 = 2;
pub const ERROR_STOP_MODE: i32 = 3;
pub const SPOTLESS: i32 = 0;
pub const WARNING_ISSUED: i32 = 1;
pub const ERROR_MESSAGE_ISSUED: i32 = 2;
pub const FATAL_ERROR_STOP: i32 = 3;
pub const NEGATE_X: i32 = 1;
pub const NEGATE_Y: i32 = 2;
pub const SWITCH_X_AND_Y: i32 = 4;
pub const FIRST_OCTANT: i32 = 1;
pub const SECOND_OCTANT: i32 = FIRST_OCTANT + SWITCH_X_AND_Y;
pub const THIRD_OCTANT: i32 = (FIRST_OCTANT + SWITCH_X_AND_Y) + NEGATE_X;
pub const FOURTH_OCTANT: i32 = FIRST_OCTANT + NEGATE_X;
pub const FIFTH_OCTANT: i32 = (FIRST_OCTANT + NEGATE_X) + NEGATE_Y;
pub const SIXTH_OCTANT: i32 = ((FIRST_OCTANT + SWITCH_X_AND_Y) + NEGATE_X) + NEGATE_Y;
pub const SEVENTH_OCTANT: i32 = (FIRST_OCTANT + SWITCH_X_AND_Y) + NEGATE_Y;
pub const EIGHTH_OCTANT: i32 = FIRST_OCTANT + NEGATE_Y;
pub const MIN_QUARTERWORD: i32 = 0;
pub const MAX_QUARTERWORD: i32 = 255;
pub const IF_TEST: i32 = 1;
pub const FI_OR_ELSE: i32 = 2;
pub const INPUT: i32 = 3;
pub const ITERATION: i32 = 4;
pub const REPEAT_LOOP: i32 = 5;
pub const EXIT_TEST: i32 = 6;
pub const RELAX: i32 = 7;
pub const SCAN_TOKENS: i32 = 8;
pub const EXPAND_AFTER: i32 = 9;
pub const DEFINED_MACRO: i32 = 10;
pub const MIN_COMMAND: i32 = DEFINED_MACRO + 1;
pub const DISPLAY_COMMAND: i32 = 11;
pub const SAVE_COMMAND: i32 = 12;
pub const INTERIM_COMMAND: i32 = 13;
pub const LET_COMMAND: i32 = 14;
pub const NEW_INTERNAL: i32 = 15;
pub const MACRO_DEF: i32 = 16;
pub const SHIP_OUT_COMMAND: i32 = 17;
pub const ADD_TO_COMMAND: i32 = 18;
pub const CULL_COMMAND: i32 = 19;
pub const TFM_COMMAND: i32 = 20;
pub const PROTECTION_COMMAND: i32 = 21;
pub const SHOW_COMMAND: i32 = 22;
pub const MODE_COMMAND: i32 = 23;
pub const RANDOM_SEED: i32 = 24;
pub const MESSAGE_COMMAND: i32 = 25;
pub const EVERY_JOB_COMMAND: i32 = 26;
pub const DELIMITERS: i32 = 27;
pub const OPEN_WINDOW: i32 = 28;
pub const SPECIAL_COMMAND: i32 = 29;
pub const TYPE_NAME: i32 = 30;
pub const MAX_STATEMENT_COMMAND: i32 = TYPE_NAME;
pub const MIN_PRIMARY_COMMAND: i32 = TYPE_NAME;
pub const LEFT_DELIMITER: i32 = 31;
pub const BEGIN_GROUP: i32 = 32;
pub const NULLARY: i32 = 33;
pub const UNARY: i32 = 34;
pub const STR_OP: i32 = 35;
pub const CYCLE: i32 = 36;
pub const PRIMARY_BINARY: i32 = 37;
pub const CAPSULE_TOKEN: i32 = 38;
pub const STRING_TOKEN: i32 = 39;
pub const INTERNAL_QUANTITY: i32 = 40;
pub const MIN_SUFFIX_TOKEN: i32 = INTERNAL_QUANTITY;
pub const TAG_TOKEN: i32 = 41;
pub const NUMERIC_TOKEN: i32 = 42;
pub const MAX_SUFFIX_TOKEN: i32 = NUMERIC_TOKEN;
pub const PLUS_OR_MINUS: i32 = 43;
pub const MAX_PRIMARY_COMMAND: i32 = PLUS_OR_MINUS;
pub const MIN_TERTIARY_COMMAND: i32 = PLUS_OR_MINUS;
pub const TERTIARY_SECONDARY_MACRO: i32 = 44;
pub const TERTIARY_BINARY: i32 = 45;
pub const MAX_TERTIARY_COMMAND: i32 = TERTIARY_BINARY;
pub const LEFT_BRACE: i32 = 46;
pub const MIN_EXPRESSION_COMMAND: i32 = LEFT_BRACE;
pub const PATH_JOIN: i32 = 47;
pub const AMPERSAND: i32 = 48;
pub const EXPRESSION_TERTIARY_MACRO: i32 = 49;
pub const EXPRESSION_BINARY: i32 = 50;
pub const EQUALS: i32 = 51;
pub const MAX_EXPRESSION_COMMAND: i32 = EQUALS;
pub const AND_COMMAND: i32 = 52;
pub const MIN_SECONDARY_COMMAND: i32 = AND_COMMAND;
pub const SECONDARY_PRIMARY_MACRO: i32 = 53;
pub const SLASH: i32 = 54;
pub const SECONDARY_BINARY: i32 = 55;
pub const MAX_SECONDARY_COMMAND: i32 = SECONDARY_BINARY;
pub const PARAM_TYPE: i32 = 56;
pub const CONTROLS: i32 = 57;
pub const TENSION: i32 = 58;
pub const AT_LEAST: i32 = 59;
pub const CURL_COMMAND: i32 = 60;
pub const MACRO_SPECIAL: i32 = 61;
pub const RIGHT_DELIMITER: i32 = 62;
pub const LEFT_BRACKET: i32 = 63;
pub const RIGHT_BRACKET: i32 = 64;
pub const RIGHT_BRACE: i32 = 65;
pub const WITH_OPTION: i32 = 66;
pub const CULL_OP: i32 = 67;
pub const THING_TO_ADD: i32 = 68;
pub const OF_TOKEN: i32 = 69;
pub const FROM_TOKEN: i32 = 70;
pub const TO_TOKEN: i32 = 71;
pub const AT_TOKEN: i32 = 72;
pub const IN_WINDOW: i32 = 73;
pub const STEP_TOKEN: i32 = 74;
pub const UNTIL_TOKEN: i32 = 75;
pub const LIG_KERN_TOKEN: i32 = 76;
pub const ASSIGNMENT: i32 = 77;
pub const SKIP_TO: i32 = 78;
pub const BCHAR_LABEL: i32 = 79;
pub const DOUBLE_COLON: i32 = 80;
pub const COLON: i32 = 81;
pub const COMMA: i32 = 82;
pub const SEMICOLON: i32 = 83;
pub const END_GROUP: i32 = 84;
pub const STOP: i32 = 85;
pub const MAX_COMMAND_CODE: i32 = STOP;
pub const OUTER_TAG: i32 = MAX_COMMAND_CODE + 1;
pub const UNDEFINED: i32 = 0;
pub const UNKNOWN_TAG: i32 = 1;
pub const VACUOUS: i32 = 1;
pub const BOOLEAN_TYPE: i32 = 2;
pub const UNKNOWN_BOOLEAN: i32 = BOOLEAN_TYPE + UNKNOWN_TAG;
pub const STRING_TYPE: i32 = 4;
pub const UNKNOWN_STRING: i32 = STRING_TYPE + UNKNOWN_TAG;
pub const PEN_TYPE: i32 = 6;
pub const UNKNOWN_PEN: i32 = PEN_TYPE + UNKNOWN_TAG;
pub const FUTURE_PEN: i32 = 8;
pub const PATH_TYPE: i32 = 9;
pub const UNKNOWN_PATH: i32 = PATH_TYPE + UNKNOWN_TAG;
pub const PICTURE_TYPE: i32 = 11;
pub const UNKNOWN_PICTURE: i32 = PICTURE_TYPE + UNKNOWN_TAG;
pub const TRANSFORM_TYPE: i32 = 13;
pub const PAIR_TYPE: i32 = 14;
pub const NUMERIC_TYPE: i32 = 15;
pub const KNOWN: i32 = 16;
pub const DEPENDENT: i32 = 17;
pub const PROTO_DEPENDENT: i32 = 18;
pub const INDEPENDENT: i32 = 19;
pub const TOKEN_LIST: i32 = 20;
pub const STRUCTURED: i32 = 21;
pub const UNSUFFIXED_MACRO: i32 = 22;
pub const SUFFIXED_MACRO: i32 = 23;
pub const ROOT: i32 = 0;
pub const SAVED_ROOT: i32 = 1;
pub const STRUCTURED_ROOT: i32 = 2;
pub const SUBSCR: i32 = 3;
pub const ATTR: i32 = 4;
pub const X_PART_SECTOR: i32 = 5;
pub const Y_PART_SECTOR: i32 = 6;
pub const XX_PART_SECTOR: i32 = 7;
pub const XY_PART_SECTOR: i32 = 8;
pub const YX_PART_SECTOR: i32 = 9;
pub const YY_PART_SECTOR: i32 = 10;
pub const CAPSULE: i32 = 11;
pub const TOKEN: i32 = 12;
pub const TRUE_CODE: i32 = 30;
pub const FALSE_CODE: i32 = 31;
pub const NULL_PICTURE_CODE: i32 = 32;
pub const NULL_PEN_CODE: i32 = 33;
pub const JOB_NAME_OP: i32 = 34;
pub const READ_STRING_OP: i32 = 35;
pub const PEN_CIRCLE: i32 = 36;
pub const NORMAL_DEVIATE: i32 = 37;
pub const ODD_OP: i32 = 38;
pub const KNOWN_OP: i32 = 39;
pub const UNKNOWN_OP: i32 = 40;
pub const NOT_OP: i32 = 41;
pub const DECIMAL: i32 = 42;
pub const REVERSE: i32 = 43;
pub const MAKE_PATH_OP: i32 = 44;
pub const MAKE_PEN_OP: i32 = 45;
pub const TOTAL_WEIGHT_OP: i32 = 46;
pub const OCT_OP: i32 = 47;
pub const HEX_OP: i32 = 48;
pub const ASCII_OP: i32 = 49;
pub const CHAR_OP: i32 = 50;
pub const LENGTH_OP: i32 = 51;
pub const TURNING_OP: i32 = 52;
pub const X_PART: i32 = 53;
pub const Y_PART: i32 = 54;
pub const XX_PART: i32 = 55;
pub const XY_PART: i32 = 56;
pub const YX_PART: i32 = 57;
pub const YY_PART: i32 = 58;
pub const SQRT_OP: i32 = 59;
pub const M_EXP_OP: i32 = 60;
pub const M_LOG_OP: i32 = 61;
pub const SIN_D_OP: i32 = 62;
pub const COS_D_OP: i32 = 63;
pub const FLOOR_OP: i32 = 64;
pub const UNIFORM_DEVIATE: i32 = 65;
pub const CHAR_EXISTS_OP: i32 = 66;
pub const ANGLE_OP: i32 = 67;
pub const CYCLE_OP: i32 = 68;
pub const PLUS: i32 = 69;
pub const MINUS: i32 = 70;
pub const TIMES: i32 = 71;
pub const OVER: i32 = 72;
pub const PYTHAG_ADD: i32 = 73;
pub const PYTHAG_SUB: i32 = 74;
pub const OR_OP: i32 = 75;
pub const AND_OP: i32 = 76;
pub const LESS_THAN: i32 = 77;
pub const LESS_OR_EQUAL: i32 = 78;
pub const GREATER_THAN: i32 = 79;
pub const GREATER_OR_EQUAL: i32 = 80;
pub const EQUAL_TO: i32 = 81;
pub const UNEQUAL_TO: i32 = 82;
pub const CONCATENATE: i32 = 83;
pub const ROTATED_BY: i32 = 84;
pub const SLANTED_BY: i32 = 85;
pub const SCALED_BY: i32 = 86;
pub const SHIFTED_BY: i32 = 87;
pub const TRANSFORMED_BY: i32 = 88;
pub const X_SCALED: i32 = 89;
pub const Y_SCALED: i32 = 90;
pub const Z_SCALED: i32 = 91;
pub const INTERSECT: i32 = 92;
pub const DOUBLE_DOT: i32 = 93;
pub const SUBSTRING_OF: i32 = 94;
pub const MIN_OF: i32 = SUBSTRING_OF;
pub const SUBPATH_OF: i32 = 95;
pub const DIRECTION_TIME_OF: i32 = 96;
pub const POINT_OF: i32 = 97;
pub const PRECONTROL_OF: i32 = 98;
pub const POSTCONTROL_OF: i32 = 99;
pub const PEN_OFFSET_OF: i32 = 100;
pub const TRACING_TITLES: i32 = 1;
pub const TRACING_EQUATIONS: i32 = 2;
pub const TRACING_CAPSULES: i32 = 3;
pub const TRACING_CHOICES: i32 = 4;
pub const TRACING_SPECS: i32 = 5;
pub const TRACING_PENS: i32 = 6;
pub const TRACING_COMMANDS: i32 = 7;
pub const TRACING_RESTORES: i32 = 8;
pub const TRACING_MACROS: i32 = 9;
pub const TRACING_EDGES: i32 = 10;
pub const TRACING_OUTPUT: i32 = 11;
pub const TRACING_STATS: i32 = 12;
pub const TRACING_ONLINE: i32 = 13;
pub const YEAR: i32 = 14;
pub const MONTH: i32 = 15;
pub const DAY: i32 = 16;
pub const TIME: i32 = 17;
pub const CHAR_CODE: i32 = 18;
pub const CHAR_EXT: i32 = 19;
pub const CHAR_WD: i32 = 20;
pub const CHAR_HT: i32 = 21;
pub const CHAR_DP: i32 = 22;
pub const CHAR_IC: i32 = 23;
pub const CHAR_DX: i32 = 24;
pub const CHAR_DY: i32 = 25;
pub const DESIGN_SIZE: i32 = 26;
pub const HPPP: i32 = 27;
pub const VPPP: i32 = 28;
pub const X_OFFSET: i32 = 29;
pub const Y_OFFSET: i32 = 30;
pub const PAUSING: i32 = 31;
pub const SHOWSTOPPING: i32 = 32;
pub const FONTMAKING: i32 = 33;
pub const PROOFING: i32 = 34;
pub const SMOOTHING: i32 = 35;
pub const AUTOROUNDING: i32 = 36;
pub const GRANULARITY: i32 = 37;
pub const FILLIN: i32 = 38;
pub const TURNING_CHECK: i32 = 39;
pub const WARNING_CHECK: i32 = 40;
pub const BOUNDARY_CHAR: i32 = 41;
pub const MAX_GIVEN_INTERNAL: i32 = 41;
pub const DIGIT_CLASS: i32 = 0;
pub const PERIOD_CLASS: i32 = 1;
pub const SPACE_CLASS: i32 = 2;
pub const PERCENT_CLASS: i32 = 3;
pub const STRING_CLASS: i32 = 4;
pub const RIGHT_PAREN_CLASS: i32 = 8;
pub const LETTER_CLASS: i32 = 9;
pub const LEFT_BRACKET_CLASS: i32 = 17;
pub const RIGHT_BRACKET_CLASS: i32 = 18;
pub const INVALID_CLASS: i32 = 20;
pub const MAX_CLASS: i32 = 20;
pub const HASH_BASE: i32 = 257;
pub const TOKEN_NODE_SIZE: i32 = 2;
pub const GENERAL_MACRO: i32 = 0;
pub const PRIMARY_MACRO: i32 = 1;
pub const SECONDARY_MACRO: i32 = 2;
pub const TERTIARY_MACRO: i32 = 3;
pub const EXPR_MACRO: i32 = 4;
pub const OF_MACRO: i32 = 5;
pub const SUFFIX_MACRO: i32 = 6;
pub const TEXT_MACRO: i32 = 7;
pub const VALUE_NODE_SIZE: i32 = 2;
pub const ATTR_NODE_SIZE: i32 = 3;
pub const SUBSCR_NODE_SIZE: i32 = 3;
pub const COLLECTIVE_SUBSCRIPT: i32 = 0;
pub const PAIR_NODE_SIZE: i32 = 4;
pub const TRANSFORM_NODE_SIZE: i32 = 12;
pub const SAVE_NODE_SIZE: i32 = 2;
pub const ENDPOINT: i32 = 0;
pub const KNOT_NODE_SIZE: i32 = 7;
pub const EXPLICIT: i32 = 1;
pub const GIVEN: i32 = 2;
pub const CURL: i32 = 3;
pub const OPEN: i32 = 4;
pub const END_CYCLE: i32 = OPEN + 1;
pub const MOVE_INCREMENT: i32 = 11;
pub const ZERO_W: i32 = 4;
pub const ROW_NODE_SIZE: i32 = 2;
pub const ZERO_FIELD: i32 = 4096;
pub const EDGE_HEADER_SIZE: i32 = 6;
pub const FAST_CASE_UP: i32 = 60;
pub const FAST_CASE_DOWN: i32 = 61;
pub const SLOW_CASE_UP: i32 = 62;
pub const SLOW_CASE_DOWN: i32 = 63;
pub const AXIS: i32 = 0;
pub const DIAGONAL: i32 = 1;
pub const DOUBLE_PATH_CODE: i32 = 0;
pub const CONTOUR_CODE: i32 = 1;
pub const ALSO_CODE: i32 = 2;
pub const PEN_NODE_SIZE: i32 = 10;
pub const COORD_NODE_SIZE: i32 = 3;
pub const INT_PACKETS: i32 = 20;
pub const INT_INCREMENT: i32 = (INT_PACKETS + INT_PACKETS) + 5;
pub const MAX_PATIENCE: i32 = 5000;
pub const WHITE: i32 = 0;
pub const BLACK: i32 = 1;
pub const S_SCALE: i32 = 64;
pub const DEP_NODE_SIZE: i32 = 2;
pub const INDEPENDENT_NEEDING_FIX: i32 = 0;
pub const FRACTION_THRESHOLD: i32 = 2685;
pub const HALF_FRACTION_THRESHOLD: i32 = 1342;
pub const SCALED_THRESHOLD: i32 = 8;
pub const HALF_SCALED_THRESHOLD: i32 = 4;
pub const INDEPENDENT_BEING_FIXED: i32 = 1;
pub const FOREVER_TEXT: i32 = MAX_IN_OPEN + 1;
pub const LOOP_TEXT: i32 = MAX_IN_OPEN + 2;
pub const PARAMETER: i32 = MAX_IN_OPEN + 3;
pub const BACKED_UP: i32 = MAX_IN_OPEN + 4;
pub const INSERTED: i32 = MAX_IN_OPEN + 5;
pub const MACRO: i32 = MAX_IN_OPEN + 6;
pub const NORMAL: i32 = 0;
pub const SKIPPING: i32 = 1;
pub const FLUSHING: i32 = 2;
pub const ABSORBING: i32 = 3;
pub const VAR_DEFINING: i32 = 4;
pub const OP_DEFINING: i32 = 5;
pub const LOOP_DEFINING: i32 = 6;
pub const SWITCH: i32 = 25;
pub const START_NUMERIC_TOKEN: i32 = 85;
pub const START_DECIMAL_TOKEN: i32 = 86;
pub const FIN_NUMERIC_TOKEN: i32 = 87;
pub const START_DEF: i32 = 1;
pub const VAR_DEF: i32 = 2;
pub const END_DEF: i32 = 0;
pub const START_FOREVER: i32 = 1;
pub const END_FOR: i32 = 0;
pub const QUOTE: i32 = 0;
pub const MACRO_PREFIX: i32 = 1;
pub const MACRO_AT: i32 = 2;
pub const MACRO_SUFFIX: i32 = 3;
pub const IF_NODE_SIZE: i32 = 2;
pub const IF_CODE: i32 = 1;
pub const FI_CODE: i32 = 2;
pub const ELSE_CODE: i32 = 3;
pub const ELSE_IF_CODE: i32 = 4;
pub const LOOP_NODE_SIZE: i32 = 2;
pub const PROGRESSION_NODE_SIZE: i32 = 4;
pub const BASE_DEFAULT_LENGTH: i32 = 18;
pub const BASE_AREA_LENGTH: i32 = 8;
pub const BASE_EXT_LENGTH: i32 = 5;
pub const BASE_EXTENSION: i32 = 742;
pub const CONTINUE_PATH: i32 = 25;
pub const FINISH_PATH: i32 = 26;
pub const SHOW_TOKEN_CODE: i32 = 0;
pub const SHOW_STATS_CODE: i32 = 1;
pub const SHOW_CODE: i32 = 2;
pub const SHOW_VAR_CODE: i32 = 3;
pub const SHOW_DEPENDENCIES_CODE: i32 = 4;
pub const DROP_CODE: i32 = 0;
pub const KEEP_CODE: i32 = 1;
pub const MESSAGE_CODE: i32 = 0;
pub const ERR_MESSAGE_CODE: i32 = 1;
pub const ERR_HELP_CODE: i32 = 2;
pub const NO_TAG: i32 = 0;
pub const LIG_TAG: i32 = 1;
pub const LIST_TAG: i32 = 2;
pub const EXT_TAG: i32 = 3;
pub const STOP_FLAG: i32 = 128 + MIN_QUARTERWORD;
pub const KERN_FLAG: i32 = 128 + MIN_QUARTERWORD;
pub const SLANT_CODE: i32 = 1;
pub const SPACE_CODE: i32 = 2;
pub const SPACE_STRETCH_CODE: i32 = 3;
pub const SPACE_SHRINK_CODE: i32 = 4;
pub const X_HEIGHT_CODE: i32 = 5;
pub const QUAD_CODE: i32 = 6;
pub const EXTRA_SPACE_CODE: i32 = 7;
pub const CHAR_LIST_CODE: i32 = 0;
pub const LIG_TABLE_CODE: i32 = 1;
pub const EXTENSIBLE_CODE: i32 = 2;
pub const HEADER_BYTE_CODE: i32 = 3;
pub const FONT_DIMEN_CODE: i32 = 4;
pub const GF_ID_BYTE: i32 = 131;
pub const PAINT_0: i32 = 0;
pub const PAINT1: i32 = 64;
pub const BOC: i32 = 67;
pub const BOC1: i32 = 68;
pub const EOC: i32 = 69;
pub const SKIP0: i32 = 70;
pub const SKIP1: i32 = 71;
pub const NEW_ROW_0: i32 = 74;
pub const MAX_NEW_ROW: i32 = 164;
pub const XXX1: i32 = 239;
pub const XXX3: i32 = 241;
pub const YYY: i32 = 243;
pub const CHAR_LOC: i32 = 245;
pub const PRE: i32 = 247;
pub const POST: i32 = 248;
pub const POST_POST: i32 = 249;
pub const OFF_BASE: i32 = 6666;
pub const BREAKPOINT: i32 = 888;
pub const MEM_MAX: i32 = 3000000;
pub const MAX_INTERNAL: i32 = 1000;
pub const BUF_SIZE: i32 = 20000;
pub const ERROR_LINE: i32 = 72;
pub const HALF_ERROR_LINE: i32 = 42;
pub const MAX_PRINT_LINE: i32 = 79;
pub const SCREEN_WIDTH: i32 = 768;
pub const SCREEN_DEPTH: i32 = 1024;
pub const STACK_SIZE: i32 = 300;
pub const MAX_STRINGS: i32 = 50000;
pub const STRING_VACANCIES: i32 = 8000;
pub const POOL_SIZE: i32 = 1000000;
pub const MOVE_SIZE: i32 = 20000;
pub const MAX_WIGGLE: i32 = 300;
pub const GF_BUF_SIZE: i32 = 16384;
pub const FILE_NAME_SIZE: i32 = 255;
pub const PATH_SIZE: i32 = 1000;
pub const BISTACK_SIZE: i32 = 785;
pub const HEADER_SIZE: i32 = 100;
pub const LIG_TABLE_SIZE: i32 = 5000;
pub const MAX_KERNS: i32 = 500;
pub const MAX_FONT_DIMEN: i32 = 50;

#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct InStateRecord {
pub index_field: i32,
pub start_field: i32,
pub loc_field: i32,
pub limit_field: i32,
pub name_field: i32,
}

/// A Metafont, about to draw one font.
pub struct Mf {
pub host: Desk,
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
pub max_pool_ptr: i32,
pub max_str_ptr: i32,
pub str_ref: Vec<i32>,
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
pub history: i32,
pub error_count: i32,
pub help_line: Vec<i32>,
pub help_ptr: i32,
pub use_err_help: bool,
pub err_help: i32,
pub interrupt: i32,
pub ok_to_interrupt: bool,
pub arith_error: bool,
pub two_to_the: Vec<i32>,
pub spec_log: Vec<i32>,
pub spec_atan: Vec<i32>,
pub n_sin: i32,
pub n_cos: i32,
pub randoms: Vec<i32>,
pub j_random: i32,
pub mem: Vec<Word>,
pub lo_mem_max: i32,
pub hi_mem_min: i32,
pub var_used: i32,
pub dyn_used: i32,
pub avail: i32,
pub mem_end: i32,
pub rover: i32,
pub internal: Vec<i32>,
pub int_name: Vec<i32>,
pub int_ptr: i32,
pub old_setting: i32,
pub sys_time: i32,
pub sys_day: i32,
pub sys_month: i32,
pub sys_year: i32,
pub char_class: Vec<i32>,
pub hash_used: i32,
pub st_count: i32,
pub hash: Vec<Word>,
pub eqtb: Vec<Word>,
pub g_pointer: i32,
pub big_node_size: Vec<i32>,
pub save_ptr: i32,
pub path_tail: i32,
pub delta_x: Vec<i32>,
pub delta_y: Vec<i32>,
pub delta: Vec<i32>,
pub psi: Vec<i32>,
pub theta: Vec<i32>,
pub uu: Vec<i32>,
pub vv: Vec<i32>,
pub ww: Vec<i32>,
pub st: i32,
pub ct: i32,
pub sf: i32,
pub cf: i32,
pub move_: Vec<i32>,
pub move_ptr: i32,
pub bisect_stack: Vec<i32>,
pub bisect_ptr: i32,
pub cur_edges: i32,
pub cur_wt: i32,
pub trace_x: i32,
pub trace_y: i32,
pub trace_yy: i32,
pub octant: i32,
pub cur_x: i32,
pub cur_y: i32,
pub octant_dir: Vec<i32>,
pub cur_spec: i32,
pub turning_number: i32,
pub cur_pen: i32,
pub cur_path_type: i32,
pub max_allowed: i32,
pub before: Vec<i32>,
pub after: Vec<i32>,
pub node_to_round: Vec<i32>,
pub cur_rounding_ptr: i32,
pub max_rounding_ptr: i32,
pub cur_gran: i32,
pub octant_number: Vec<i32>,
pub octant_code: Vec<i32>,
pub rev_turns: bool,
pub y_corr: Vec<i32>,
pub xy_corr: Vec<i32>,
pub z_corr: Vec<i32>,
pub x_corr: Vec<i32>,
pub m0: i32,
pub n0: i32,
pub m1: i32,
pub n1: i32,
pub d0: i32,
pub d1: i32,
pub env_move: Vec<i32>,
pub tol_step: i32,
pub cur_t: i32,
pub cur_tt: i32,
pub time_to_go: i32,
pub max_t: i32,
pub delx: i32,
pub dely: i32,
pub tol: i32,
pub uv: i32,
pub xy: i32,
pub three_l: i32,
pub appr_t: i32,
pub appr_tt: i32,
pub screen_started: bool,
pub screen_ok: bool,
pub window_open: Vec<bool>,
pub left_col: Vec<i32>,
pub right_col: Vec<i32>,
pub top_row: Vec<i32>,
pub bot_row: Vec<i32>,
pub m_window: Vec<i32>,
pub n_window: Vec<i32>,
pub window_time: Vec<i32>,
pub row_transition: Vec<i32>,
pub serial_no: i32,
pub fix_needed: bool,
pub watch_coefs: bool,
pub dep_final: i32,
pub cur_cmd: i32,
pub cur_mod: i32,
pub cur_sym: i32,
pub input_stack: Vec<InStateRecord>,
pub input_ptr: i32,
pub max_in_stack: i32,
pub cur_input: InStateRecord,
pub in_open: i32,
pub open_parens: i32,
pub line: i32,
pub line_stack: Vec<i32>,
pub param_stack: Vec<i32>,
pub param_ptr: i32,
pub max_param_stack: i32,
pub file_ptr: i32,
pub scanner_status: i32,
pub warning_info: i32,
pub force_eof: bool,
pub bg_loc: i32,
pub eg_loc: i32,
pub cond_ptr: i32,
pub if_limit: i32,
pub cur_if: i32,
pub if_line: i32,
pub loop_ptr: i32,
pub cur_name: i32,
pub cur_area: i32,
pub cur_ext: i32,
pub area_delimiter: i32,
pub ext_delimiter: i32,
pub mf_base_default: Vec<u8>,
pub job_name: i32,
pub log_opened: bool,
pub log_name: i32,
pub gf_ext: i32,
pub output_file_name: i32,
pub cur_type: i32,
pub cur_exp: i32,
pub max_c: Vec<i32>,
pub max_ptr: Vec<i32>,
pub max_link: Vec<i32>,
pub var_flag: i32,
pub txx: i32,
pub txy: i32,
pub tyx: i32,
pub tyy: i32,
pub tx: i32,
pub ty: i32,
pub start_sym: i32,
pub long_help_seen: bool,
pub metric_file_name: i32,
pub bc: i32,
pub ec: i32,
pub tfm_width: Vec<i32>,
pub tfm_height: Vec<i32>,
pub tfm_depth: Vec<i32>,
pub tfm_ital_corr: Vec<i32>,
pub char_exists: Vec<bool>,
pub char_tag: Vec<i32>,
pub char_remainder: Vec<i32>,
pub header_byte: Vec<i32>,
pub lig_kern: Vec<Word>,
pub nl: i32,
pub kern: Vec<i32>,
pub nk: i32,
pub exten: Vec<Word>,
pub ne: i32,
pub param: Vec<i32>,
pub np: i32,
pub nw: i32,
pub nh: i32,
pub nd: i32,
pub ni: i32,
pub skip_table: Vec<i32>,
pub lk_started: bool,
pub bchar: i32,
pub bch_label: i32,
pub ll: i32,
pub lll: i32,
pub label_loc: Vec<i32>,
pub label_char: Vec<u8>,
pub label_ptr: i32,
pub perturbation: i32,
pub excess: i32,
pub dimen_head: Vec<i32>,
pub max_tfm_dimen: i32,
pub tfm_changed: i32,
pub gf_min_m: i32,
pub gf_max_m: i32,
pub gf_min_n: i32,
pub gf_max_n: i32,
pub gf_prev_ptr: i32,
pub total_chars: i32,
pub char_ptr: Vec<i32>,
pub gf_dx: Vec<i32>,
pub gf_dy: Vec<i32>,
pub gf_buf: Vec<u8>,
pub half_buf: i32,
pub gf_limit: i32,
pub gf_ptr: i32,
pub gf_offset: i32,
pub boc_c: i32,
pub boc_p: i32,
pub base_ident: i32,
pub ready_already: i32,
}

impl Mf {
pub fn new(host: Desk) -> Self {
Self {
host,
bad: Default::default(),
xord: zeros::<u8>((255) - (0) + 1),
xchr: zeros::<u8>((255) - (0) + 1),
name_of_file: zeros::<u8>((FILE_NAME_SIZE) - (1) + 1),
name_length: Default::default(),
buffer: zeros::<u8>((BUF_SIZE) - (0) + 1),
first: Default::default(),
last: Default::default(),
max_buf_stack: Default::default(),
str_pool: zeros::<u8>((POOL_SIZE) - (0) + 1),
str_start: zeros::<i32>((MAX_STRINGS) - (0) + 1),
pool_ptr: Default::default(),
str_ptr: Default::default(),
init_pool_ptr: Default::default(),
init_str_ptr: Default::default(),
max_pool_ptr: Default::default(),
max_str_ptr: Default::default(),
str_ref: zeros::<i32>((MAX_STRINGS) - (0) + 1),
selector: Default::default(),
dig: zeros::<i32>((22) - (0) + 1),
tally: Default::default(),
term_offset: Default::default(),
file_offset: Default::default(),
trick_buf: zeros::<u8>((ERROR_LINE) - (0) + 1),
trick_count: Default::default(),
first_count: Default::default(),
interaction: Default::default(),
deletions_allowed: Default::default(),
history: Default::default(),
error_count: Default::default(),
help_line: zeros::<i32>((5) - (0) + 1),
help_ptr: Default::default(),
use_err_help: Default::default(),
err_help: Default::default(),
interrupt: Default::default(),
ok_to_interrupt: Default::default(),
arith_error: Default::default(),
two_to_the: zeros::<i32>((30) - (0) + 1),
spec_log: zeros::<i32>((28) - (1) + 1),
spec_atan: zeros::<i32>((26) - (1) + 1),
n_sin: Default::default(),
n_cos: Default::default(),
randoms: zeros::<i32>((54) - (0) + 1),
j_random: Default::default(),
mem: zeros::<Word>((MEM_MAX) - (0) + 1),
lo_mem_max: Default::default(),
hi_mem_min: Default::default(),
var_used: Default::default(),
dyn_used: Default::default(),
avail: Default::default(),
mem_end: Default::default(),
rover: Default::default(),
internal: zeros::<i32>((MAX_INTERNAL) - (1) + 1),
int_name: zeros::<i32>((MAX_INTERNAL) - (1) + 1),
int_ptr: Default::default(),
old_setting: Default::default(),
sys_time: Default::default(),
sys_day: Default::default(),
sys_month: Default::default(),
sys_year: Default::default(),
char_class: zeros::<i32>((255) - (0) + 1),
hash_used: Default::default(),
st_count: Default::default(),
hash: zeros::<Word>(((HASH_BASE + HASH_SIZE) + 12) - (1) + 1),
eqtb: zeros::<Word>(((HASH_BASE + HASH_SIZE) + 12) - (1) + 1),
g_pointer: Default::default(),
big_node_size: zeros::<i32>((PAIR_TYPE) - (TRANSFORM_TYPE) + 1),
save_ptr: Default::default(),
path_tail: Default::default(),
delta_x: zeros::<i32>((PATH_SIZE) - (0) + 1),
delta_y: zeros::<i32>((PATH_SIZE) - (0) + 1),
delta: zeros::<i32>((PATH_SIZE) - (0) + 1),
psi: zeros::<i32>((PATH_SIZE) - (1) + 1),
theta: zeros::<i32>((PATH_SIZE) - (0) + 1),
uu: zeros::<i32>((PATH_SIZE) - (0) + 1),
vv: zeros::<i32>((PATH_SIZE) - (0) + 1),
ww: zeros::<i32>((PATH_SIZE) - (0) + 1),
st: Default::default(),
ct: Default::default(),
sf: Default::default(),
cf: Default::default(),
move_: zeros::<i32>((MOVE_SIZE) - (0) + 1),
move_ptr: Default::default(),
bisect_stack: zeros::<i32>((BISTACK_SIZE) - (0) + 1),
bisect_ptr: Default::default(),
cur_edges: Default::default(),
cur_wt: Default::default(),
trace_x: Default::default(),
trace_y: Default::default(),
trace_yy: Default::default(),
octant: Default::default(),
cur_x: Default::default(),
cur_y: Default::default(),
octant_dir: zeros::<i32>((SIXTH_OCTANT) - (FIRST_OCTANT) + 1),
cur_spec: Default::default(),
turning_number: Default::default(),
cur_pen: Default::default(),
cur_path_type: Default::default(),
max_allowed: Default::default(),
before: zeros::<i32>((MAX_WIGGLE) - (0) + 1),
after: zeros::<i32>((MAX_WIGGLE) - (0) + 1),
node_to_round: zeros::<i32>((MAX_WIGGLE) - (0) + 1),
cur_rounding_ptr: Default::default(),
max_rounding_ptr: Default::default(),
cur_gran: Default::default(),
octant_number: zeros::<i32>((SIXTH_OCTANT) - (FIRST_OCTANT) + 1),
octant_code: zeros::<i32>((8) - (1) + 1),
rev_turns: Default::default(),
y_corr: zeros::<i32>((SIXTH_OCTANT) - (FIRST_OCTANT) + 1),
xy_corr: zeros::<i32>((SIXTH_OCTANT) - (FIRST_OCTANT) + 1),
z_corr: zeros::<i32>((SIXTH_OCTANT) - (FIRST_OCTANT) + 1),
x_corr: zeros::<i32>((SIXTH_OCTANT) - (FIRST_OCTANT) + 1),
m0: Default::default(),
n0: Default::default(),
m1: Default::default(),
n1: Default::default(),
d0: Default::default(),
d1: Default::default(),
env_move: zeros::<i32>((MOVE_SIZE) - (0) + 1),
tol_step: Default::default(),
cur_t: Default::default(),
cur_tt: Default::default(),
time_to_go: Default::default(),
max_t: Default::default(),
delx: Default::default(),
dely: Default::default(),
tol: Default::default(),
uv: Default::default(),
xy: Default::default(),
three_l: Default::default(),
appr_t: Default::default(),
appr_tt: Default::default(),
screen_started: Default::default(),
screen_ok: Default::default(),
window_open: zeros::<bool>((15) - (0) + 1),
left_col: zeros::<i32>((15) - (0) + 1),
right_col: zeros::<i32>((15) - (0) + 1),
top_row: zeros::<i32>((15) - (0) + 1),
bot_row: zeros::<i32>((15) - (0) + 1),
m_window: zeros::<i32>((15) - (0) + 1),
n_window: zeros::<i32>((15) - (0) + 1),
window_time: zeros::<i32>((15) - (0) + 1),
row_transition: zeros::<i32>((SCREEN_WIDTH) - (0) + 1),
serial_no: Default::default(),
fix_needed: Default::default(),
watch_coefs: Default::default(),
dep_final: Default::default(),
cur_cmd: Default::default(),
cur_mod: Default::default(),
cur_sym: Default::default(),
input_stack: (0..(STACK_SIZE) - (0) + 1).map(|_| Default::default()).collect(),
input_ptr: Default::default(),
max_in_stack: Default::default(),
cur_input: Default::default(),
in_open: Default::default(),
open_parens: Default::default(),
line: Default::default(),
line_stack: zeros::<i32>((MAX_IN_OPEN) - (1) + 1),
param_stack: zeros::<i32>((PARAM_SIZE) - (0) + 1),
param_ptr: Default::default(),
max_param_stack: Default::default(),
file_ptr: Default::default(),
scanner_status: Default::default(),
warning_info: Default::default(),
force_eof: Default::default(),
bg_loc: Default::default(),
eg_loc: Default::default(),
cond_ptr: Default::default(),
if_limit: Default::default(),
cur_if: Default::default(),
if_line: Default::default(),
loop_ptr: Default::default(),
cur_name: Default::default(),
cur_area: Default::default(),
cur_ext: Default::default(),
area_delimiter: Default::default(),
ext_delimiter: Default::default(),
mf_base_default: zeros::<u8>((BASE_DEFAULT_LENGTH) - (1) + 1),
job_name: Default::default(),
log_opened: Default::default(),
log_name: Default::default(),
gf_ext: Default::default(),
output_file_name: Default::default(),
cur_type: Default::default(),
cur_exp: Default::default(),
max_c: zeros::<i32>((PROTO_DEPENDENT) - (DEPENDENT) + 1),
max_ptr: zeros::<i32>((PROTO_DEPENDENT) - (DEPENDENT) + 1),
max_link: zeros::<i32>((PROTO_DEPENDENT) - (DEPENDENT) + 1),
var_flag: Default::default(),
txx: Default::default(),
txy: Default::default(),
tyx: Default::default(),
tyy: Default::default(),
tx: Default::default(),
ty: Default::default(),
start_sym: Default::default(),
long_help_seen: Default::default(),
metric_file_name: Default::default(),
bc: Default::default(),
ec: Default::default(),
tfm_width: zeros::<i32>((255) - (0) + 1),
tfm_height: zeros::<i32>((255) - (0) + 1),
tfm_depth: zeros::<i32>((255) - (0) + 1),
tfm_ital_corr: zeros::<i32>((255) - (0) + 1),
char_exists: zeros::<bool>((255) - (0) + 1),
char_tag: zeros::<i32>((255) - (0) + 1),
char_remainder: zeros::<i32>((255) - (0) + 1),
header_byte: zeros::<i32>((HEADER_SIZE) - (1) + 1),
lig_kern: zeros::<Word>((LIG_TABLE_SIZE) - (0) + 1),
nl: Default::default(),
kern: zeros::<i32>((MAX_KERNS) - (0) + 1),
nk: Default::default(),
exten: zeros::<Word>((255) - (0) + 1),
ne: Default::default(),
param: zeros::<i32>((MAX_FONT_DIMEN) - (1) + 1),
np: Default::default(),
nw: Default::default(),
nh: Default::default(),
nd: Default::default(),
ni: Default::default(),
skip_table: zeros::<i32>((255) - (0) + 1),
lk_started: Default::default(),
bchar: Default::default(),
bch_label: Default::default(),
ll: Default::default(),
lll: Default::default(),
label_loc: zeros::<i32>((256) - (0) + 1),
label_char: zeros::<u8>((256) - (1) + 1),
label_ptr: Default::default(),
perturbation: Default::default(),
excess: Default::default(),
dimen_head: zeros::<i32>((4) - (1) + 1),
max_tfm_dimen: Default::default(),
tfm_changed: Default::default(),
gf_min_m: Default::default(),
gf_max_m: Default::default(),
gf_min_n: Default::default(),
gf_max_n: Default::default(),
gf_prev_ptr: Default::default(),
total_chars: Default::default(),
char_ptr: zeros::<i32>((255) - (0) + 1),
gf_dx: zeros::<i32>((255) - (0) + 1),
gf_dy: zeros::<i32>((255) - (0) + 1),
gf_buf: zeros::<u8>((GF_BUF_SIZE) - (0) + 1),
half_buf: Default::default(),
gf_limit: Default::default(),
gf_ptr: Default::default(),
gf_offset: Default::default(),
boc_c: Default::default(),
boc_p: Default::default(),
base_ident: Default::default(),
ready_already: Default::default(),
}
}

pub fn initialize(&mut self) {
let mut i: i32 = Default::default();
let mut k: i32 = Default::default();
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
self.xchr[i as usize] = 32;
}
for t98 in 127..=255 { i = t98;
self.xchr[i as usize] = 32;
}
for t100 in FIRST_TEXT_CHAR..=LAST_TEXT_CHAR { i = t100;
self.xord[usize::from((i) as u8)] = (127) as u8;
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
self.error_count = 0;
self.help_ptr = 0;
self.use_err_help = false;
self.err_help = 0;
self.interrupt = 0;
self.ok_to_interrupt = true;
self.arith_error = false;
self.two_to_the[0] = 1;
for t109 in 1..=30 { k = t109;
let t110 = k as usize;
let t111 = 2 * self.two_to_the[(k - 1) as usize];
self.two_to_the[t110] = t111;
}
self.spec_log[0] = 93032640;
self.spec_log[1] = 38612034;
self.spec_log[2] = 17922280;
self.spec_log[3] = 8662214;
self.spec_log[4] = 4261238;
self.spec_log[5] = 2113709;
self.spec_log[6] = 1052693;
self.spec_log[7] = 525315;
self.spec_log[8] = 262400;
self.spec_log[9] = 131136;
self.spec_log[10] = 65552;
self.spec_log[11] = 32772;
self.spec_log[12] = 16385;
for t125 in 14..=27 { k = t125;
let t126 = (k - 1) as usize;
let t127 = self.two_to_the[(27 - k) as usize];
self.spec_log[t126] = t127;
}
self.spec_log[27] = 1;
self.spec_atan[0] = 27855475;
self.spec_atan[1] = 14718068;
self.spec_atan[2] = 7471121;
self.spec_atan[3] = 3750058;
self.spec_atan[4] = 1876857;
self.spec_atan[5] = 938658;
self.spec_atan[6] = 469357;
self.spec_atan[7] = 234682;
self.spec_atan[8] = 117342;
self.spec_atan[9] = 58671;
self.spec_atan[10] = 29335;
self.spec_atan[11] = 14668;
self.spec_atan[12] = 7334;
self.spec_atan[13] = 3667;
self.spec_atan[14] = 1833;
self.spec_atan[15] = 917;
self.spec_atan[16] = 458;
self.spec_atan[17] = 229;
self.spec_atan[18] = 115;
self.spec_atan[19] = 57;
self.spec_atan[20] = 29;
self.spec_atan[21] = 14;
self.spec_atan[22] = 7;
self.spec_atan[23] = 4;
self.spec_atan[24] = 2;
self.spec_atan[25] = 1;
for t155 in 1..=MAX_GIVEN_INTERNAL { k = t155;
self.internal[(k - 1) as usize] = 0;
}
self.int_ptr = MAX_GIVEN_INTERNAL;
for t157 in 48..=57 { k = t157;
self.char_class[k as usize] = DIGIT_CLASS;
}
self.char_class[46] = PERIOD_CLASS;
self.char_class[32] = SPACE_CLASS;
self.char_class[37] = PERCENT_CLASS;
self.char_class[34] = STRING_CLASS;
self.char_class[44] = 5;
self.char_class[59] = 6;
self.char_class[40] = 7;
self.char_class[41] = RIGHT_PAREN_CLASS;
for t167 in 65..=90 { k = t167;
self.char_class[k as usize] = LETTER_CLASS;
}
for t169 in 97..=122 { k = t169;
self.char_class[k as usize] = LETTER_CLASS;
}
self.char_class[95] = LETTER_CLASS;
self.char_class[60] = 10;
self.char_class[61] = 10;
self.char_class[62] = 10;
self.char_class[58] = 10;
self.char_class[124] = 10;
self.char_class[96] = 11;
self.char_class[39] = 11;
self.char_class[43] = 12;
self.char_class[45] = 12;
self.char_class[47] = 13;
self.char_class[42] = 13;
self.char_class[92] = 13;
self.char_class[33] = 14;
self.char_class[63] = 14;
self.char_class[35] = 15;
self.char_class[38] = 15;
self.char_class[64] = 15;
self.char_class[36] = 15;
self.char_class[94] = 16;
self.char_class[126] = 16;
self.char_class[91] = LEFT_BRACKET_CLASS;
self.char_class[93] = RIGHT_BRACKET_CLASS;
self.char_class[123] = 19;
self.char_class[125] = 19;
for t196 in 0..=32 - 1 { k = t196;
self.char_class[k as usize] = INVALID_CLASS;
}
for t198 in 127..=255 { k = t198;
self.char_class[k as usize] = INVALID_CLASS;
}
self.hash[0].set_lh(0);
self.hash[0].set_rh(0);
self.eqtb[0].set_lh(TAG_TOKEN);
self.eqtb[0].set_rh(MEM_MIN);
for t204 in 2..=(HASH_BASE + HASH_SIZE) + 12 { k = t204;
let t205 = (k - 1) as usize;
let t206 = self.hash[0];
self.hash[t205] = t206;
let t207 = (k - 1) as usize;
let t208 = self.eqtb[0];
self.eqtb[t207] = t208;
}
self.big_node_size[(TRANSFORM_TYPE - TRANSFORM_TYPE) as usize] = TRANSFORM_NODE_SIZE;
self.big_node_size[(PAIR_TYPE - TRANSFORM_TYPE) as usize] = PAIR_NODE_SIZE;
self.save_ptr = MEM_MIN;
self.octant_dir[(FIRST_OCTANT - FIRST_OCTANT) as usize] = 548;
self.octant_dir[(SECOND_OCTANT - FIRST_OCTANT) as usize] = 549;
self.octant_dir[(THIRD_OCTANT - FIRST_OCTANT) as usize] = 550;
self.octant_dir[(FOURTH_OCTANT - FIRST_OCTANT) as usize] = 551;
self.octant_dir[(FIFTH_OCTANT - FIRST_OCTANT) as usize] = 552;
self.octant_dir[(SIXTH_OCTANT - FIRST_OCTANT) as usize] = 553;
self.octant_dir[(SEVENTH_OCTANT - FIRST_OCTANT) as usize] = 554;
self.octant_dir[(EIGHTH_OCTANT - FIRST_OCTANT) as usize] = 555;
self.max_rounding_ptr = 0;
self.octant_code[0] = FIRST_OCTANT;
self.octant_code[1] = SECOND_OCTANT;
self.octant_code[2] = THIRD_OCTANT;
self.octant_code[3] = FOURTH_OCTANT;
self.octant_code[4] = FIFTH_OCTANT;
self.octant_code[5] = SIXTH_OCTANT;
self.octant_code[6] = SEVENTH_OCTANT;
self.octant_code[7] = EIGHTH_OCTANT;
for t227 in 1..=8 { k = t227;
let t228 = (self.octant_code[(k - 1) as usize] - FIRST_OCTANT) as usize;
self.octant_number[t228] = k;
}
self.rev_turns = false;
self.x_corr[(FIRST_OCTANT - FIRST_OCTANT) as usize] = 0;
self.y_corr[(FIRST_OCTANT - FIRST_OCTANT) as usize] = 0;
self.xy_corr[(FIRST_OCTANT - FIRST_OCTANT) as usize] = 0;
self.x_corr[(SECOND_OCTANT - FIRST_OCTANT) as usize] = 0;
self.y_corr[(SECOND_OCTANT - FIRST_OCTANT) as usize] = 0;
self.xy_corr[(SECOND_OCTANT - FIRST_OCTANT) as usize] = 1;
self.x_corr[(THIRD_OCTANT - FIRST_OCTANT) as usize] = -1;
self.y_corr[(THIRD_OCTANT - FIRST_OCTANT) as usize] = 1;
self.xy_corr[(THIRD_OCTANT - FIRST_OCTANT) as usize] = 0;
self.x_corr[(FOURTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.y_corr[(FOURTH_OCTANT - FIRST_OCTANT) as usize] = 0;
self.xy_corr[(FOURTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.x_corr[(FIFTH_OCTANT - FIRST_OCTANT) as usize] = 0;
self.y_corr[(FIFTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.xy_corr[(FIFTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.x_corr[(SIXTH_OCTANT - FIRST_OCTANT) as usize] = 0;
self.y_corr[(SIXTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.xy_corr[(SIXTH_OCTANT - FIRST_OCTANT) as usize] = 0;
self.x_corr[(SEVENTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.y_corr[(SEVENTH_OCTANT - FIRST_OCTANT) as usize] = 0;
self.xy_corr[(SEVENTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.x_corr[(EIGHTH_OCTANT - FIRST_OCTANT) as usize] = -1;
self.y_corr[(EIGHTH_OCTANT - FIRST_OCTANT) as usize] = 1;
self.xy_corr[(EIGHTH_OCTANT - FIRST_OCTANT) as usize] = 0;
for t253 in 1..=8 { k = t253;
let t254 = (k - FIRST_OCTANT) as usize;
let t255 = self.xy_corr[(k - FIRST_OCTANT) as usize] - self.x_corr[(k - FIRST_OCTANT) as usize];
self.z_corr[t254] = t255;
}
self.screen_started = false;
self.screen_ok = false;
for t256 in 0..=15 { k = t256;
self.window_open[k as usize] = false;
self.window_time[k as usize] = 0;
}
self.fix_needed = false;
self.watch_coefs = true;
self.cond_ptr = MEM_MIN;
self.if_limit = NORMAL;
self.cur_if = 0;
self.if_line = 0;
self.loop_ptr = MEM_MIN;
self.mf_base_default = b"MFbases:plain.base".to_vec();
self.cur_exp = 0;
self.var_flag = 0;
self.start_sym = 0;
self.long_help_seen = false;
for t259 in 0..=255 { k = t259;
self.tfm_width[k as usize] = 0;
self.tfm_height[k as usize] = 0;
self.tfm_depth[k as usize] = 0;
self.tfm_ital_corr[k as usize] = 0;
self.char_exists[k as usize] = false;
self.char_tag[k as usize] = NO_TAG;
self.char_remainder[k as usize] = 0;
self.skip_table[k as usize] = LIG_TABLE_SIZE;
}
for t268 in 1..=HEADER_SIZE { k = t268;
self.header_byte[(k - 1) as usize] = -1;
}
self.bc = 255;
self.ec = 0;
self.nl = 0;
self.nk = 0;
self.ne = 0;
self.np = 0;
self.internal[(BOUNDARY_CHAR - 1) as usize] = -65536;
self.bch_label = LIG_TABLE_SIZE;
self.label_loc[0] = -1;
self.label_ptr = 0;
self.gf_prev_ptr = 0;
self.total_chars = 0;
self.half_buf = GF_BUF_SIZE / 2;
self.gf_limit = GF_BUF_SIZE;
self.gf_ptr = 0;
self.gf_offset = 0;
self.base_ident = 0;
}

pub fn print_ln(&mut self) {
match self.selector {
3 => { // term_and_log
self.write_byte(Stream::TermOut, b'\n');
self.write_byte(Stream::LogFile, b'\n');
self.term_offset = 0;
self.file_offset = 0;
}
2 => { // log_only
self.write_byte(Stream::LogFile, b'\n');
self.file_offset = 0;
}
1 => { // term_only
self.write_byte(Stream::TermOut, b'\n');
self.term_offset = 0;
}
0 | 4 | 5 => { // no_print, pseudo, new_string
}
_ => {
}
}
}

pub fn print_char(&mut self, mut s: i32) {
match self.selector {
3 => { // term_and_log
self.write_byte(Stream::TermOut, self.xchr[s as usize]);
self.write_byte(Stream::LogFile, self.xchr[s as usize]);
self.term_offset = self.term_offset + 1;
self.file_offset = self.file_offset + 1;
if self.term_offset == MAX_PRINT_LINE {
self.write_byte(Stream::TermOut, b'\n');
self.term_offset = 0;
}
if self.file_offset == MAX_PRINT_LINE {
self.write_byte(Stream::LogFile, b'\n');
self.file_offset = 0;
}
}
2 => { // log_only
self.write_byte(Stream::LogFile, self.xchr[s as usize]);
self.file_offset = self.file_offset + 1;
if self.file_offset == MAX_PRINT_LINE {
self.print_ln();
}
}
1 => { // term_only
self.write_byte(Stream::TermOut, self.xchr[s as usize]);
self.term_offset = self.term_offset + 1;
if self.term_offset == MAX_PRINT_LINE {
self.print_ln();
}
}
0 => { // no_print
}
4 => { // pseudo
if self.tally < self.trick_count {
let t1 = (self.tally % ERROR_LINE) as usize;
let t2 = (s) as u8;
self.trick_buf[t1] = t2;
}
}
5 => { // new_string
if self.pool_ptr < POOL_SIZE {
let t3 = self.pool_ptr as usize;
let t4 = (s) as u8;
self.str_pool[t3] = t4;
self.pool_ptr = self.pool_ptr + 1;
}
}
_ => {
}
}
self.tally = self.tally + 1;
}

pub fn print(&mut self, mut s: i32) {
let mut j: i32 = Default::default();
if (s < 0) || (s >= self.str_ptr) {
s = 259;
}
if (s < 256) && (self.selector > PSEUDO) {
self.print_char(s);
} else {
j = self.str_start[s as usize];
while j < self.str_start[(s + 1) as usize] {
self.print_char(i32::from(self.str_pool[j as usize]));
j = j + 1;
}
}
}

pub fn slow_print(&mut self, mut s: i32) {
let mut j: i32 = Default::default();
if (s < 0) || (s >= self.str_ptr) {
s = 259;
}
if (s < 256) && (self.selector > PSEUDO) {
self.print_char(s);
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

pub fn print_the_digs(&mut self, mut k: i32) {
while k > 0 {
k = k - 1;
self.print_char(48 + self.dig[k as usize]);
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

pub fn print_scaled(&mut self, mut s: i32) {
let mut delta: i32 = Default::default();
if s < 0 {
self.print_char(45);
s = -s;
}
self.print_int(s / 65536);
s = (10 * (s % 65536)) + 5;
if s != 5 {
delta = 10;
self.print_char(46);
loop {
if delta > 65536 {
s = (s + 32768) - (delta / 2);
}
self.print_char(48 + (s / 65536));
s = 10 * (s % 65536);
delta = delta * 10;
if s <= delta { break; } }
}
}

pub fn print_two(&mut self, mut x: i32, mut y: i32) {
self.print_char(40);
self.print_scaled(x);
self.print_char(44);
self.print_scaled(y);
self.print_char(41);
}

pub fn print_type(&mut self, mut t: i32) {
match t {
1 => { // vacuous
self.print(324);
}
2 => { // boolean_type
self.print(325);
}
3 => { // unknown_boolean
self.print(326);
}
4 => { // string_type
self.print(327);
}
5 => { // unknown_string
self.print(328);
}
6 => { // pen_type
self.print(329);
}
7 => { // unknown_pen
self.print(330);
}
8 => { // future_pen
self.print(331);
}
9 => { // path_type
self.print(332);
}
10 => { // unknown_path
self.print(333);
}
11 => { // picture_type
self.print(334);
}
12 => { // unknown_picture
self.print(335);
}
13 => { // transform_type
self.print(336);
}
14 => { // pair_type
self.print(337);
}
16 => { // known
self.print(338);
}
17 => { // dependent
self.print(339);
}
18 => { // proto_dependent
self.print(340);
}
15 => { // numeric_type
self.print(341);
}
19 => { // independent
self.print(342);
}
20 => { // token_list
self.print(343);
}
21 => { // structured
self.print(344);
}
22 => { // unsuffixed_macro
self.print(345);
}
23 => { // suffixed_macro
self.print(346);
}
_ => {
self.print(347);
}
}
}

pub fn begin_diagnostic(&mut self) {
self.old_setting = self.selector;
if (self.internal[(TRACING_ONLINE - 1) as usize] <= 0) && (self.selector == TERM_AND_LOG) {
self.selector = self.selector - 1;
if self.history == SPOTLESS {
self.history = WARNING_ISSUED;
}
}
}

pub fn end_diagnostic(&mut self, mut blank_line: bool) {
self.print_nl(285);
if blank_line {
self.print_ln();
}
self.selector = self.old_setting;
}

pub fn print_diagnostic(&mut self, mut s: i32, mut t: i32, mut nuline: bool) {
self.begin_diagnostic();
if nuline {
self.print_nl(s);
} else {
self.print(s);
}
self.print(265);
self.print_int(self.line);
self.print(t);
self.print_char(58);
}

pub fn print_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
self.slow_print(a);
self.slow_print(n);
self.slow_print(e);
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

pub fn get_next(&mut self) {
let mut k: i32 = Default::default();
let mut c: i32 = Default::default();
let mut class: i32 = Default::default();
let mut n: i32 = Default::default();
let mut f: i32 = Default::default();
'restart_again1: loop {
self.cur_sym = 0;
'exit_on1: {
if self.cur_input.index_field <= MAX_IN_OPEN {
'found_on2: {
'fin_numeric_token_on2: {
'start_decimal_token_on2: {
'start_numeric_token_on2: {
'switch_again2: loop {
c = i32::from(self.buffer[self.cur_input.loc_field as usize]);
self.cur_input.loc_field = self.cur_input.loc_field + 1;
class = self.char_class[c as usize];
match class {
0 => { // digit_class
break 'start_numeric_token_on2;
}
1 => { // period_class
class = self.char_class[usize::from(self.buffer[self.cur_input.loc_field as usize])];
if class > PERIOD_CLASS {
continue 'switch_again2;
} else {
if class < PERIOD_CLASS {
n = 0;
break 'start_decimal_token_on2;
}
}
}
2 => { // space_class
continue 'switch_again2;
}
3 => { // percent_class
if self.cur_input.name_field > 2 {
self.line = self.line + 1;
self.first = self.cur_input.start_field;
if !self.force_eof {
if self.input_ln(Stream::InputFile(self.cur_input.index_field), true) {
self.firm_up_the_line();
} else {
self.force_eof = true;
}
}
if self.force_eof {
self.print_char(41);
self.open_parens = self.open_parens - 1;
self.flush_terminal();
self.force_eof = false;
self.end_file_reading();
if self.check_outer_validity() {
continue 'restart_again1;
} else {
continue 'restart_again1;
}
}
let t3 = self.cur_input.limit_field as usize;
let t4 = (37) as u8;
self.buffer[t3] = t4;
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
} else {
if self.input_ptr > 0 {
self.end_file_reading();
continue 'restart_again1;
}
if self.selector < LOG_ONLY {
self.open_log_file();
}
if self.interaction > NONSTOP_MODE {
if self.cur_input.limit_field == self.cur_input.start_field {
self.print_nl(651);
}
self.print_ln();
self.first = self.cur_input.start_field;
self.print(42);
self.term_input();
self.cur_input.limit_field = self.last;
let t5 = self.cur_input.limit_field as usize;
let t6 = (37) as u8;
self.buffer[t5] = t6;
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
} else {
self.fatal_error(652);
}
}
if self.interrupt != 0 {
self.pause_for_instructions();
}
continue 'switch_again2;
}
4 => { // string_class
if i32::from(self.buffer[self.cur_input.loc_field as usize]) == 34 {
self.cur_mod = 285;
} else {
k = self.cur_input.loc_field;
let t7 = (self.cur_input.limit_field + 1) as usize;
let t8 = (34) as u8;
self.buffer[t7] = t8;
loop {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
if i32::from(self.buffer[self.cur_input.loc_field as usize]) == 34 { break; } }
if self.cur_input.loc_field > self.cur_input.limit_field {
self.cur_input.loc_field = self.cur_input.limit_field;
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(644);
self.help_ptr = 3;
self.help_line[2] = 645;
self.help_line[1] = 646;
self.help_line[0] = 647;
self.deletions_allowed = false;
self.error();
self.deletions_allowed = true;
continue 'restart_again1;
}
if (self.cur_input.loc_field == (k + 1)) && ((self.str_start[(i32::from(self.buffer[k as usize]) + 1) as usize] - self.str_start[usize::from(self.buffer[k as usize])]) == 1) {
self.cur_mod = i32::from(self.buffer[k as usize]);
} else {
if ((self.pool_ptr + self.cur_input.loc_field) - k) > self.max_pool_ptr {
if ((self.pool_ptr + self.cur_input.loc_field) - k) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = (self.pool_ptr + self.cur_input.loc_field) - k;
}
loop {
let t12 = self.pool_ptr as usize;
let t13 = self.buffer[k as usize];
self.str_pool[t12] = t13;
self.pool_ptr = self.pool_ptr + 1;
k = k + 1;
if k == self.cur_input.loc_field { break; } }
self.cur_mod = self.make_string();
}
}
self.cur_input.loc_field = self.cur_input.loc_field + 1;
self.cur_cmd = STRING_TOKEN;
break 'exit_on1;
}
5 | 6 | 7 | 8 => { // 5, 6, 7, 8
k = self.cur_input.loc_field - 1;
break 'found_on2;
}
20 => { // invalid_class
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(641);
self.help_ptr = 2;
self.help_line[1] = 642;
self.help_line[0] = 643;
self.deletions_allowed = false;
self.error();
self.deletions_allowed = true;
continue 'restart_again1;
}
_ => {
}
}
break; }
k = self.cur_input.loc_field - 1;
while self.char_class[usize::from(self.buffer[self.cur_input.loc_field as usize])] == class {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
break 'found_on2;
}
n = c - 48;
while self.char_class[usize::from(self.buffer[self.cur_input.loc_field as usize])] == DIGIT_CLASS {
if n < 4096 {
n = ((10 * n) + i32::from(self.buffer[self.cur_input.loc_field as usize])) - 48;
}
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
'done_on2: {
if i32::from(self.buffer[self.cur_input.loc_field as usize]) == 46 {
if self.char_class[usize::from(self.buffer[(self.cur_input.loc_field + 1) as usize])] == DIGIT_CLASS {
break 'done_on2;
}
}
f = 0;
break 'fin_numeric_token_on2;
}
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
k = 0;
loop {
if k < 17 {
let t16 = k as usize;
let t17 = i32::from(self.buffer[self.cur_input.loc_field as usize]) - 48;
self.dig[t16] = t17;
k = k + 1;
}
self.cur_input.loc_field = self.cur_input.loc_field + 1;
if self.char_class[usize::from(self.buffer[self.cur_input.loc_field as usize])] != DIGIT_CLASS { break; } }
f = self.round_decimals(k);
if f == 65536 {
n = n + 1;
f = 0;
}
}
if n < 4096 {
self.cur_mod = (n * 65536) + f;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(648);
self.help_ptr = 2;
self.help_line[1] = 649;
self.help_line[0] = 650;
self.deletions_allowed = false;
self.error();
self.deletions_allowed = true;
self.cur_mod = 268435455;
}
self.cur_cmd = NUMERIC_TOKEN;
break 'exit_on1;
}
self.cur_sym = self.id_lookup(k, self.cur_input.loc_field - k);
} else {
if self.cur_input.loc_field >= self.hi_mem_min {
self.cur_sym = self.mem[self.cur_input.loc_field as usize].lh();
self.cur_input.loc_field = self.mem[self.cur_input.loc_field as usize].rh();
if self.cur_sym >= (((HASH_BASE + HASH_SIZE) + 12) + 1) {
if self.cur_sym >= ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) {
if self.cur_sym >= (((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE) {
self.cur_sym = self.cur_sym - PARAM_SIZE;
}
self.begin_token_list(self.param_stack[((self.cur_input.limit_field + self.cur_sym) - ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE)) as usize], PARAMETER);
continue 'restart_again1;
} else {
self.cur_cmd = CAPSULE_TOKEN;
self.cur_mod = self.param_stack[((self.cur_input.limit_field + self.cur_sym) - (((HASH_BASE + HASH_SIZE) + 12) + 1)) as usize];
self.cur_sym = 0;
break 'exit_on1;
}
}
} else {
if self.cur_input.loc_field > MEM_MIN {
if self.mem[self.cur_input.loc_field as usize].b1() == TOKEN {
self.cur_mod = self.mem[(self.cur_input.loc_field + 1) as usize].int();
if self.mem[self.cur_input.loc_field as usize].b0() == KNOWN {
self.cur_cmd = NUMERIC_TOKEN;
} else {
self.cur_cmd = STRING_TOKEN;
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
let t20 = self.cur_mod as usize;
let t21 = self.str_ref[self.cur_mod as usize] + 1;
self.str_ref[t20] = t21;
}
}
} else {
self.cur_mod = self.cur_input.loc_field;
self.cur_cmd = CAPSULE_TOKEN;
}
self.cur_input.loc_field = self.mem[self.cur_input.loc_field as usize].rh();
break 'exit_on1;
} else {
self.end_token_list();
continue 'restart_again1;
}
}
}
self.cur_cmd = self.eqtb[(self.cur_sym - 1) as usize].lh();
self.cur_mod = self.eqtb[(self.cur_sym - 1) as usize].rh();
if self.cur_cmd >= OUTER_TAG {
if self.check_outer_validity() {
self.cur_cmd = self.cur_cmd - OUTER_TAG;
} else {
continue 'restart_again1;
}
}
}
break; }
}

pub fn term_input(&mut self) {
let mut k: i32 = Default::default();
self.flush_terminal();
if !self.input_ln(Stream::TermIn, true) {
self.fatal_error(260);
}
self.term_offset = 0;
self.selector = self.selector - 1;
if self.last != self.first {
for t1 in self.first..=self.last - 1 { k = t1;
self.print(i32::from(self.buffer[k as usize]));
}
}
self.print_ln();
let t2 = self.last as usize;
let t3 = (37) as u8;
self.buffer[t2] = t3;
self.selector = self.selector + 1;
}

pub fn show_context(&mut self) {
let mut old_setting: i32 = Default::default();
let mut i: i32 = Default::default();
let mut l: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
self.file_ptr = self.input_ptr;
let t2 = self.file_ptr as usize;
let t3 = self.cur_input;
self.input_stack[t2] = t3;
'done_on1: {
loop {
self.cur_input = self.input_stack[self.file_ptr as usize];
if (((self.file_ptr == self.input_ptr) || (self.cur_input.index_field <= MAX_IN_OPEN)) || (self.cur_input.index_field != BACKED_UP)) || (self.cur_input.loc_field != MEM_MIN) {
self.tally = 0;
old_setting = self.selector;
if self.cur_input.index_field <= MAX_IN_OPEN {
if self.cur_input.name_field <= 1 {
if (self.cur_input.name_field == 0) && (self.file_ptr == 0) {
self.print_nl(603);
} else {
self.print_nl(604);
}
} else {
if self.cur_input.name_field == 2 {
self.print_nl(605);
} else {
self.print_nl(606);
self.print_int(self.line);
}
}
self.print_char(32);
l = self.tally;
self.tally = 0;
self.selector = PSEUDO;
self.trick_count = 1000000;
if self.cur_input.limit_field > 0 {
for t4 in self.cur_input.start_field..=self.cur_input.limit_field - 1 { i = t4;
if i == self.cur_input.loc_field {
self.first_count = self.tally;
self.trick_count = ((self.tally + 1) + ERROR_LINE) - HALF_ERROR_LINE;
if self.trick_count < ERROR_LINE {
self.trick_count = ERROR_LINE;
}
}
self.print(i32::from(self.buffer[i as usize]));
}
}
} else {
match self.cur_input.index_field {
26 => { // forever_text
self.print_nl(607);
}
27 => { // loop_text
self.print_nl(612);
p = self.param_stack[self.cur_input.limit_field as usize];
if p != MEM_MIN {
if self.mem[p as usize].rh() == (MEM_MIN + 1) {
self.print_exp(p, 0);
} else {
self.show_token_list(p, MEM_MIN, 20, self.tally);
}
}
self.print(613);
}
28 => { // parameter
self.print_nl(608);
}
29 => { // backed_up
if self.cur_input.loc_field == MEM_MIN {
self.print_nl(609);
} else {
self.print_nl(610);
}
}
30 => { // inserted
self.print_nl(611);
}
31 => { // macro
self.print_ln();
if self.cur_input.name_field != MEM_MIN {
self.slow_print(self.hash[(self.cur_input.name_field - 1) as usize].rh());
} else {
p = self.param_stack[self.cur_input.limit_field as usize];
if p == MEM_MIN {
self.show_token_list(self.param_stack[(self.cur_input.limit_field + 1) as usize], MEM_MIN, 20, self.tally);
} else {
q = p;
while self.mem[q as usize].rh() != MEM_MIN {
q = self.mem[q as usize].rh();
}
let t5 = q as usize;
let t6 = self.param_stack[(self.cur_input.limit_field + 1) as usize];
self.mem[t5].set_rh(t6);
self.show_token_list(p, MEM_MIN, 20, self.tally);
self.mem[q as usize].set_rh(MEM_MIN);
}
}
self.print(501);
}
_ => {
self.print_nl(63);
}
}
l = self.tally;
self.tally = 0;
self.selector = PSEUDO;
self.trick_count = 1000000;
if self.cur_input.index_field != MACRO {
self.show_token_list(self.cur_input.start_field, self.cur_input.loc_field, 100000, 0);
} else {
self.show_macro(self.cur_input.start_field, self.cur_input.loc_field, 100000);
}
}
self.selector = old_setting;
if self.trick_count == 1000000 {
self.first_count = self.tally;
self.trick_count = ((self.tally + 1) + ERROR_LINE) - HALF_ERROR_LINE;
if self.trick_count < ERROR_LINE {
self.trick_count = ERROR_LINE;
}
}
if self.tally < self.trick_count {
m = self.tally - self.first_count;
} else {
m = self.trick_count - self.first_count;
}
if (l + self.first_count) <= HALF_ERROR_LINE {
p = 0;
n = l + self.first_count;
} else {
self.print(276);
p = ((l + self.first_count) - HALF_ERROR_LINE) + 3;
n = HALF_ERROR_LINE;
}
for t8 in p..=self.first_count - 1 { q = t8;
self.print_char(i32::from(self.trick_buf[(q % ERROR_LINE) as usize]));
}
self.print_ln();
for t9 in 1..=n { q = t9;
self.print_char(32);
}
if (m + n) <= ERROR_LINE {
p = self.first_count + m;
} else {
p = self.first_count + ((ERROR_LINE - n) - 3);
}
for t10 in self.first_count..=p - 1 { q = t10;
self.print_char(i32::from(self.trick_buf[(q % ERROR_LINE) as usize]));
}
if (m + n) > ERROR_LINE {
self.print(276);
}
}
if self.cur_input.index_field <= MAX_IN_OPEN {
if (self.cur_input.name_field > 2) || (self.file_ptr == 0) {
break 'done_on1;
}
}
self.file_ptr = self.file_ptr - 1;
}
}
self.cur_input = self.input_stack[self.input_ptr as usize];
}

pub fn begin_file_reading(&mut self) {
if self.in_open == MAX_IN_OPEN {
self.overflow(615, MAX_IN_OPEN);
}
if self.first == BUF_SIZE {
self.overflow(256, BUF_SIZE);
}
self.in_open = self.in_open + 1;
if self.input_ptr > self.max_in_stack {
self.max_in_stack = self.input_ptr;
if self.input_ptr == STACK_SIZE {
self.overflow(614, STACK_SIZE);
}
}
let t1 = self.input_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
self.input_ptr = self.input_ptr + 1;
self.cur_input.index_field = self.in_open;
let t3 = (self.cur_input.index_field - 1) as usize;
let t4 = self.line;
self.line_stack[t3] = t4;
self.cur_input.start_field = self.first;
self.cur_input.name_field = 0;
}

pub fn open_log_file(&mut self) {
let mut old_setting: i32 = Default::default();
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
let mut m: i32 = Default::default();
let mut months: Vec<u8> = zeros::<u8>((36) - (1) + 1);
old_setting = self.selector;
if self.job_name == 0 {
self.job_name = 751;
}
self.pack_job_name(752);
while !self.a_open_out(Stream::LogFile) {
self.selector = TERM_ONLY;
self.prompt_file_name(754, 752);
}
self.log_name = self.a_make_name_string(Stream::LogFile);
self.selector = LOG_ONLY;
self.log_opened = true;
self.write_text(Stream::LogFile, "This is METAFONT, Version 2.71828182");
self.slow_print(self.base_ident);
self.print(755);
self.print_int(self.sys_day);
self.print_char(32);
months = b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC".to_vec();
for t1 in (3 * self.sys_month) - 2..=3 * self.sys_month { k = t1;
self.write_byte(Stream::LogFile, months[(k - 1) as usize]);
}
self.print_char(32);
self.print_int(self.sys_year);
self.print_char(32);
self.print_dd(self.sys_time / 60);
self.print_char(58);
self.print_dd(self.sys_time % 60);
let t2 = self.input_ptr as usize;
let t3 = self.cur_input;
self.input_stack[t2] = t3;
self.print_nl(753);
l = self.input_stack[0].limit_field - 1;
for t4 in 1..=l { k = t4;
self.print(i32::from(self.buffer[k as usize]));
}
self.print_ln();
self.selector = old_setting + 2;
}

pub fn close_files_and_terminate(&mut self) {
let mut k: i32 = Default::default();
let mut lh: i32 = Default::default();
let mut lk_offset: i32 = Default::default();
let mut p: i32 = Default::default();
let mut x: i32 = Default::default();
if self.internal[(TRACING_STATS - 1) as usize] > 0 {
if self.log_opened {
self.write_byte(Stream::LogFile, 32);
self.write_byte(Stream::LogFile, b'\n');
self.write_text(Stream::LogFile, "Here is how much of METAFONT's memory");
self.write_text(Stream::LogFile, " you used:");
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.max_str_ptr - self.init_str_ptr);
self.write_text(Stream::LogFile, " string");
if self.max_str_ptr != (self.init_str_ptr + 1) {
self.write_byte(Stream::LogFile, 115);
}
self.write_text(Stream::LogFile, " out of ");
self.write_int(Stream::LogFile, MAX_STRINGS - self.init_str_ptr);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.max_pool_ptr - self.init_pool_ptr);
self.write_text(Stream::LogFile, " string characters out of ");
self.write_int(Stream::LogFile, POOL_SIZE - self.init_pool_ptr);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, (((self.lo_mem_max - MEM_MIN) + self.mem_end) - self.hi_mem_min) + 2);
self.write_text(Stream::LogFile, " words of memory out of ");
self.write_int(Stream::LogFile, (self.mem_end + 1) - MEM_MIN);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.st_count);
self.write_text(Stream::LogFile, " symbolic tokens out of ");
self.write_int(Stream::LogFile, HASH_SIZE);
self.write_byte(Stream::LogFile, b'\n');
self.write_byte(Stream::LogFile, 32);
self.write_int(Stream::LogFile, self.max_in_stack);
self.write_text(Stream::LogFile, "i,");
self.write_int(Stream::LogFile, self.int_ptr);
self.write_text(Stream::LogFile, "n,");
self.write_int(Stream::LogFile, self.max_rounding_ptr);
self.write_text(Stream::LogFile, "r,");
self.write_int(Stream::LogFile, self.max_param_stack);
self.write_text(Stream::LogFile, "p,");
self.write_int(Stream::LogFile, self.max_buf_stack + 1);
self.write_text(Stream::LogFile, "b stack positions out of ");
self.write_int(Stream::LogFile, STACK_SIZE);
self.write_text(Stream::LogFile, "i,");
self.write_int(Stream::LogFile, MAX_INTERNAL);
self.write_text(Stream::LogFile, "n,");
self.write_int(Stream::LogFile, MAX_WIGGLE);
self.write_text(Stream::LogFile, "r,");
self.write_int(Stream::LogFile, PARAM_SIZE);
self.write_text(Stream::LogFile, "p,");
self.write_int(Stream::LogFile, BUF_SIZE);
self.write_byte(Stream::LogFile, 98);
self.write_byte(Stream::LogFile, b'\n');
}
}
if (self.gf_prev_ptr > 0) || (self.internal[(FONTMAKING - 1) as usize] > 0) {
self.rover = (((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) + 1) + 1;
let t1 = self.rover as usize;
self.mem[t1].set_rh(268435455);
self.lo_mem_max = self.hi_mem_min - 1;
if (self.lo_mem_max - self.rover) > 268435455 {
self.lo_mem_max = 268435455 + self.rover;
}
let t2 = self.rover as usize;
let t3 = self.lo_mem_max - self.rover;
self.mem[t2].set_lh(t3);
let t4 = (self.rover + 1) as usize;
let t5 = self.rover;
self.mem[t4].set_lh(t5);
let t6 = (self.rover + 1) as usize;
let t7 = self.rover;
self.mem[t6].set_rh(t7);
let t8 = self.lo_mem_max as usize;
self.mem[t8].set_rh(MEM_MIN);
let t9 = self.lo_mem_max as usize;
self.mem[t9].set_lh(MEM_MIN);
self.mem[(3000000 - 1) as usize].set_rh(((((MEM_MIN + 3) + 10) + 2) + 2) + 2);
for t11 in self.bc..=self.ec { k = t11;
if self.char_exists[k as usize] {
let t12 = self.sort_in(self.tfm_width[k as usize]);
let t13 = k as usize;
self.tfm_width[t13] = t12;
}
}
self.nw = self.skimp(255) + 1;
let t14 = 0;
let t15 = self.mem[(3000000 - 1) as usize].rh();
self.dimen_head[t14] = t15;
if self.perturbation >= 4096 {
self.tfm_warning(CHAR_WD);
}
self.fix_design_size();
self.fix_check_sum();
if self.internal[(FONTMAKING - 1) as usize] > 0 {
self.mem[(3000000 - 1) as usize].set_rh(((((MEM_MIN + 3) + 10) + 2) + 2) + 2);
for t17 in self.bc..=self.ec { k = t17;
if self.char_exists[k as usize] {
if self.tfm_height[k as usize] == 0 {
self.tfm_height[k as usize] = ((MEM_MIN + 3) + 10) + 2;
} else {
let t19 = self.sort_in(self.tfm_height[k as usize]);
let t20 = k as usize;
self.tfm_height[t20] = t19;
}
}
}
self.nh = self.skimp(15) + 1;
let t21 = 1;
let t22 = self.mem[(3000000 - 1) as usize].rh();
self.dimen_head[t21] = t22;
if self.perturbation >= 4096 {
self.tfm_warning(CHAR_HT);
}
self.mem[(3000000 - 1) as usize].set_rh(((((MEM_MIN + 3) + 10) + 2) + 2) + 2);
for t24 in self.bc..=self.ec { k = t24;
if self.char_exists[k as usize] {
if self.tfm_depth[k as usize] == 0 {
self.tfm_depth[k as usize] = ((MEM_MIN + 3) + 10) + 2;
} else {
let t26 = self.sort_in(self.tfm_depth[k as usize]);
let t27 = k as usize;
self.tfm_depth[t27] = t26;
}
}
}
self.nd = self.skimp(15) + 1;
let t28 = 2;
let t29 = self.mem[(3000000 - 1) as usize].rh();
self.dimen_head[t28] = t29;
if self.perturbation >= 4096 {
self.tfm_warning(CHAR_DP);
}
self.mem[(3000000 - 1) as usize].set_rh(((((MEM_MIN + 3) + 10) + 2) + 2) + 2);
for t31 in self.bc..=self.ec { k = t31;
if self.char_exists[k as usize] {
if self.tfm_ital_corr[k as usize] == 0 {
self.tfm_ital_corr[k as usize] = ((MEM_MIN + 3) + 10) + 2;
} else {
let t33 = self.sort_in(self.tfm_ital_corr[k as usize]);
let t34 = k as usize;
self.tfm_ital_corr[t34] = t33;
}
}
}
self.ni = self.skimp(63) + 1;
let t35 = 3;
let t36 = self.mem[(3000000 - 1) as usize].rh();
self.dimen_head[t35] = t36;
if self.perturbation >= 4096 {
self.tfm_warning(CHAR_IC);
}
self.internal[(FONTMAKING - 1) as usize] = 0;
if self.job_name == 0 {
self.open_log_file();
}
self.pack_job_name(1045);
while !self.b_open_out(Stream::TfmFile) {
self.prompt_file_name(1046, 1045);
}
self.metric_file_name = self.b_make_name_string(Stream::TfmFile);
k = HEADER_SIZE;
while self.header_byte[(k - 1) as usize] < 0 {
k = k - 1;
}
lh = (k + 3) / 4;
if self.bc > self.ec {
self.bc = 1;
}
self.bchar = self.round_unscaled(self.internal[(BOUNDARY_CHAR - 1) as usize]);
if (self.bchar < 0) || (self.bchar > 255) {
self.bchar = -1;
self.lk_started = false;
lk_offset = 0;
} else {
self.lk_started = true;
lk_offset = 1;
}
k = self.label_ptr;
if (self.label_loc[k as usize] + lk_offset) > 255 {
lk_offset = 0;
self.lk_started = false;
loop {
let t38 = usize::from(self.label_char[(k - 1) as usize]);
self.char_remainder[t38] = lk_offset;
while self.label_loc[(k - 1) as usize] == self.label_loc[k as usize] {
k = k - 1;
let t39 = usize::from(self.label_char[(k - 1) as usize]);
self.char_remainder[t39] = lk_offset;
}
lk_offset = lk_offset + 1;
k = k - 1;
if (lk_offset + self.label_loc[k as usize]) < 256 { break; } }
}
if lk_offset > 0 {
while k > 0 {
let t40 = usize::from(self.label_char[(k - 1) as usize]);
let t41 = self.char_remainder[usize::from(self.label_char[(k - 1) as usize])] + lk_offset;
self.char_remainder[t40] = t41;
k = k - 1;
}
}
if self.bch_label < LIG_TABLE_SIZE {
let t42 = self.nl as usize;
let t43 = 255 + MIN_QUARTERWORD;
self.lig_kern[t42].set_b0(t43);
let t44 = self.nl as usize;
let t45 = 0 + MIN_QUARTERWORD;
self.lig_kern[t44].set_b1(t45);
let t46 = self.nl as usize;
let t47 = ((self.bch_label + lk_offset) / 256) + MIN_QUARTERWORD;
self.lig_kern[t46].set_b2(t47);
let t48 = self.nl as usize;
let t49 = ((self.bch_label + lk_offset) % 256) + MIN_QUARTERWORD;
self.lig_kern[t48].set_b3(t49);
self.nl = self.nl + 1;
}
self.tfm_two(((((((((((6 + lh) + ((self.ec - self.bc) + 1)) + self.nw) + self.nh) + self.nd) + self.ni) + self.nl) + lk_offset) + self.nk) + self.ne) + self.np);
self.tfm_two(lh);
self.tfm_two(self.bc);
self.tfm_two(self.ec);
self.tfm_two(self.nw);
self.tfm_two(self.nh);
self.tfm_two(self.nd);
self.tfm_two(self.ni);
self.tfm_two(self.nl + lk_offset);
self.tfm_two(self.nk);
self.tfm_two(self.ne);
self.tfm_two(self.np);
for t50 in 1..=4 * lh { k = t50;
if self.header_byte[(k - 1) as usize] < 0 {
self.header_byte[(k - 1) as usize] = 0;
}
self.write_byte(Stream::TfmFile, (self.header_byte[(k - 1) as usize]) as u8);
}
for t52 in self.bc..=self.ec { k = t52;
if !self.char_exists[k as usize] {
self.tfm_four(0);
} else {
self.write_byte(Stream::TfmFile, (self.mem[self.tfm_width[k as usize] as usize].lh()) as u8);
self.write_byte(Stream::TfmFile, ((self.mem[self.tfm_height[k as usize] as usize].lh() * 16) + self.mem[self.tfm_depth[k as usize] as usize].lh()) as u8);
self.write_byte(Stream::TfmFile, ((self.mem[self.tfm_ital_corr[k as usize] as usize].lh() * 4) + self.char_tag[k as usize]) as u8);
self.write_byte(Stream::TfmFile, (self.char_remainder[k as usize]) as u8);
}
}
self.tfm_changed = 0;
for t53 in 1..=4 { k = t53;
self.tfm_four(0);
p = self.dimen_head[(k - 1) as usize];
while p != (((((MEM_MIN + 3) + 10) + 2) + 2) + 2) {
{ let t54 = self.dimen_out(self.mem[(p + 1) as usize].int()); self.tfm_four(t54) };
p = self.mem[p as usize].rh();
}
}
for t55 in 0..=255 { k = t55;
if self.skip_table[k as usize] < LIG_TABLE_SIZE {
self.print_nl(1048);
self.print_int(k);
self.print(1049);
self.ll = self.skip_table[k as usize];
loop {
self.lll = self.lig_kern[self.ll as usize].b0() - MIN_QUARTERWORD;
let t56 = self.ll as usize;
self.lig_kern[t56].set_b0(STOP_FLAG);
self.ll = self.ll - self.lll;
if self.lll == 0 { break; } }
}
}
if self.lk_started {
self.write_byte(Stream::TfmFile, (255) as u8);
self.write_byte(Stream::TfmFile, (self.bchar) as u8);
self.tfm_two(0);
} else {
for t57 in 1..=lk_offset { k = t57;
self.ll = self.label_loc[self.label_ptr as usize];
if self.bchar < 0 {
self.write_byte(Stream::TfmFile, (254) as u8);
self.write_byte(Stream::TfmFile, (0) as u8);
} else {
self.write_byte(Stream::TfmFile, (255) as u8);
self.write_byte(Stream::TfmFile, (self.bchar) as u8);
}
self.tfm_two(self.ll + lk_offset);
loop {
self.label_ptr = self.label_ptr - 1;
if self.label_loc[self.label_ptr as usize] < self.ll { break; } }
}
}
for t58 in 0..=self.nl - 1 { k = t58;
self.tfm_qqqq(self.lig_kern[k as usize]);
}
for t59 in 0..=self.nk - 1 { k = t59;
{ let t60 = self.dimen_out(self.kern[k as usize]); self.tfm_four(t60) };
}
for t61 in 0..=self.ne - 1 { k = t61;
self.tfm_qqqq(self.exten[k as usize]);
}
for t62 in 1..=self.np { k = t62;
if k == 1 {
if self.param[0].abs() < 134217728 {
self.tfm_four(self.param[0] * 16);
} else {
self.tfm_changed = self.tfm_changed + 1;
if self.param[0] > 0 {
self.tfm_four(2147483647);
} else {
self.tfm_four(-2147483647);
}
}
} else {
{ let t63 = self.dimen_out(self.param[(k - 1) as usize]); self.tfm_four(t63) };
}
}
if self.tfm_changed > 0 {
if self.tfm_changed == 1 {
self.print_nl(1050);
} else {
self.print_nl(40);
self.print_int(self.tfm_changed);
self.print(1051);
}
self.print(1052);
}
if self.internal[(TRACING_STATS - 1) as usize] > 0 {
self.write_byte(Stream::LogFile, 32);
self.write_byte(Stream::LogFile, b'\n');
if self.bch_label < LIG_TABLE_SIZE {
self.nl = self.nl - 1;
}
self.write_text(Stream::LogFile, "(You used ");
self.write_int(Stream::LogFile, self.nw);
self.write_text(Stream::LogFile, "w,");
self.write_int(Stream::LogFile, self.nh);
self.write_text(Stream::LogFile, "h,");
self.write_int(Stream::LogFile, self.nd);
self.write_text(Stream::LogFile, "d,");
self.write_int(Stream::LogFile, self.ni);
self.write_text(Stream::LogFile, "i,");
self.write_int(Stream::LogFile, self.nl);
self.write_text(Stream::LogFile, "l,");
self.write_int(Stream::LogFile, self.nk);
self.write_text(Stream::LogFile, "k,");
self.write_int(Stream::LogFile, self.ne);
self.write_text(Stream::LogFile, "e,");
self.write_int(Stream::LogFile, self.np);
self.write_text(Stream::LogFile, "p metric file positions");
self.write_byte(Stream::LogFile, b'\n');
self.write_text(Stream::LogFile, "  out of ");
self.write_text(Stream::LogFile, "256w,16h,16d,64i,");
self.write_int(Stream::LogFile, LIG_TABLE_SIZE);
self.write_text(Stream::LogFile, "l,");
self.write_int(Stream::LogFile, MAX_KERNS);
self.write_text(Stream::LogFile, "k,256e,");
self.write_int(Stream::LogFile, MAX_FONT_DIMEN);
self.write_text(Stream::LogFile, "p)");
self.write_byte(Stream::LogFile, b'\n');
}
self.print_nl(1047);
self.slow_print(self.metric_file_name);
self.print_char(46);
self.b_close(Stream::TfmFile);
}
if self.gf_prev_ptr > 0 {
let t64 = self.gf_ptr as usize;
let t65 = (POST) as u8;
self.gf_buf[t64] = t65;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(self.gf_prev_ptr);
self.gf_prev_ptr = (self.gf_offset + self.gf_ptr) - 5;
self.gf_four(self.internal[(DESIGN_SIZE - 1) as usize] * 16);
for t66 in 1..=4 { k = t66;
let t67 = self.gf_ptr as usize;
let t68 = (self.header_byte[(k - 1) as usize]) as u8;
self.gf_buf[t67] = t68;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}
self.gf_four(self.internal[(HPPP - 1) as usize]);
self.gf_four(self.internal[(VPPP - 1) as usize]);
self.gf_four(self.gf_min_m);
self.gf_four(self.gf_max_m);
self.gf_four(self.gf_min_n);
self.gf_four(self.gf_max_n);
for t69 in 0..=255 { k = t69;
if self.char_exists[k as usize] {
x = self.gf_dx[k as usize] / 65536;
if (((self.gf_dy[k as usize] == 0) && (x >= 0)) && (x < 256)) && (self.gf_dx[k as usize] == (x * 65536)) {
let t70 = self.gf_ptr as usize;
let t71 = (CHAR_LOC + 1) as u8;
self.gf_buf[t70] = t71;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t72 = self.gf_ptr as usize;
let t73 = (k) as u8;
self.gf_buf[t72] = t73;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t74 = self.gf_ptr as usize;
let t75 = (x) as u8;
self.gf_buf[t74] = t75;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
let t76 = self.gf_ptr as usize;
let t77 = (CHAR_LOC) as u8;
self.gf_buf[t76] = t77;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t78 = self.gf_ptr as usize;
let t79 = (k) as u8;
self.gf_buf[t78] = t79;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(self.gf_dx[k as usize]);
self.gf_four(self.gf_dy[k as usize]);
}
x = self.mem[(self.tfm_width[k as usize] + 1) as usize].int();
if x.abs() > self.max_tfm_dimen {
if x > 0 {
x = 16777216 - 1;
} else {
x = 1 - 16777216;
}
} else {
x = self.make_scaled(x * 16, self.internal[(DESIGN_SIZE - 1) as usize]);
}
self.gf_four(x);
self.gf_four(self.char_ptr[k as usize]);
}
}
let t80 = self.gf_ptr as usize;
let t81 = (POST_POST) as u8;
self.gf_buf[t80] = t81;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(self.gf_prev_ptr);
let t82 = self.gf_ptr as usize;
let t83 = (GF_ID_BYTE) as u8;
self.gf_buf[t82] = t83;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
k = 4 + ((GF_BUF_SIZE - self.gf_ptr) % 4);
while k > 0 {
let t84 = self.gf_ptr as usize;
let t85 = (223) as u8;
self.gf_buf[t84] = t85;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
k = k - 1;
}
if self.gf_limit == self.half_buf {
self.write_gf(self.half_buf, GF_BUF_SIZE - 1);
}
if self.gf_ptr > 0 {
self.write_gf(0, self.gf_ptr - 1);
}
self.print_nl(1063);
self.slow_print(self.output_file_name);
self.print(558);
self.print_int(self.total_chars);
self.print(1064);
if self.total_chars != 1 {
self.print_char(115);
}
self.print(1065);
self.print_int(self.gf_offset + self.gf_ptr);
self.print(1066);
self.b_close(Stream::GfFile);
}
}
if self.log_opened {
self.write_byte(Stream::LogFile, b'\n');
self.a_close(Stream::LogFile);
self.selector = self.selector - 2;
if self.selector == TERM_ONLY {
self.print_nl(1074);
self.slow_print(self.log_name);
self.print_char(46);
}
}
}

pub fn clear_for_error_prompt(&mut self) {
while (((self.cur_input.index_field <= MAX_IN_OPEN) && (self.cur_input.name_field == 0)) && (self.input_ptr > 0)) && (self.cur_input.loc_field == self.cur_input.limit_field) {
self.end_file_reading();
}
self.print_ln();
}

pub fn flush_string(&mut self, mut s: i32) {
if s < (self.str_ptr - 1) {
self.str_ref[s as usize] = 0;
} else {
loop {
self.str_ptr = self.str_ptr - 1;
if self.str_ref[(self.str_ptr - 1) as usize] != 0 { break; } }
}
self.pool_ptr = self.str_start[self.str_ptr as usize];
}

pub fn jump_out(&mut self) {
self.leave(); // to end_of_mf
}

pub fn error(&mut self) {
let mut c: i32 = Default::default();
let mut s1: i32 = Default::default();
let mut s2: i32 = Default::default();
let mut s3: i32 = Default::default();
let mut j: i32 = Default::default();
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
self.print(263);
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
s1 = self.cur_cmd;
s2 = self.cur_mod;
s3 = self.cur_sym;
self.ok_to_interrupt = false;
if ((self.last > (self.first + 1)) && (i32::from(self.buffer[(self.first + 1) as usize]) >= 48)) && (i32::from(self.buffer[(self.first + 1) as usize]) <= 57) {
c = ((c * 10) + i32::from(self.buffer[(self.first + 1) as usize])) - (48 * 11);
} else {
c = c - 48;
}
while c > 0 {
self.get_next();
if self.cur_cmd == STRING_TOKEN {
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
if self.str_ref[self.cur_mod as usize] > 1 {
let t3 = self.cur_mod as usize;
let t4 = self.str_ref[self.cur_mod as usize] - 1;
self.str_ref[t3] = t4;
} else {
self.flush_string(self.cur_mod);
}
}
}
c = c - 1;
}
self.cur_cmd = s1;
self.cur_mod = s2;
self.cur_sym = s3;
self.ok_to_interrupt = true;
self.help_ptr = 2;
self.help_line[1] = 278;
self.help_line[0] = 279;
self.show_context();
continue 'continue_again2;
}
}
69 => { // 69
if self.file_ptr > 0 {
if self.input_stack[self.file_ptr as usize].name_field >= 256 {
self.print_nl(264);
self.slow_print(self.input_stack[self.file_ptr as usize].name_field);
self.print(265);
self.print_int(self.line);
self.interaction = SCROLL_MODE;
self.jump_out();
}
}
}
72 => { // 72
if self.use_err_help {
j = self.str_start[self.err_help as usize];
while j < self.str_start[(self.err_help + 1) as usize] {
if i32::from(self.str_pool[j as usize]) != 37 {
self.print(i32::from(self.str_pool[j as usize]));
} else {
if (j + 1) == self.str_start[(self.err_help + 1) as usize] {
self.print_ln();
} else {
if i32::from(self.str_pool[(j + 1) as usize]) != 37 {
self.print_ln();
} else {
j = j + 1;
self.print_char(37);
}
}
}
j = j + 1;
}
self.use_err_help = false;
} else {
if self.help_ptr == 0 {
self.help_ptr = 2;
self.help_line[1] = 280;
self.help_line[0] = 281;
}
loop {
self.help_ptr = self.help_ptr - 1;
self.print(self.help_line[self.help_ptr as usize]);
self.print_ln();
if self.help_ptr == 0 { break; } }
}
self.help_ptr = 4;
self.help_line[3] = 282;
self.help_line[2] = 281;
self.help_line[1] = 283;
self.help_line[0] = 284;
continue 'continue_again2;
}
73 => { // 73
self.begin_file_reading();
if self.last > (self.first + 1) {
self.cur_input.loc_field = self.first + 1;
let t13 = self.first as usize;
let t14 = (32) as u8;
self.buffer[t13] = t14;
} else {
self.print(277);
self.term_input();
self.cur_input.loc_field = self.first;
}
self.first = self.last + 1;
self.cur_input.limit_field = self.last;
break 'exit_on1;
}
81 | 82 | 83 => { // 81, 82, 83
self.error_count = 0;
self.interaction = (BATCH_MODE + c) - 81;
self.print(272);
match c {
81 => { // 81
self.print(273);
self.selector = self.selector - 1;
}
82 => { // 82
self.print(274);
}
83 => { // 83
self.print(275);
}
_ => {
}
}
self.print(276);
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
self.print(266);
self.print_nl(267);
self.print_nl(268);
if self.file_ptr > 0 {
if self.input_stack[self.file_ptr as usize].name_field >= 256 {
self.print(269);
}
}
if self.deletions_allowed {
self.print_nl(270);
}
self.print_nl(271);
}
}
self.error_count = self.error_count + 1;
if self.error_count == 100 {
self.print_nl(262);
self.history = FATAL_ERROR_STOP;
self.jump_out();
}
if self.interaction > BATCH_MODE {
self.selector = self.selector - 1;
}
if self.use_err_help {
self.print_nl(285);
j = self.str_start[self.err_help as usize];
while j < self.str_start[(self.err_help + 1) as usize] {
if i32::from(self.str_pool[j as usize]) != 37 {
self.print(i32::from(self.str_pool[j as usize]));
} else {
if (j + 1) == self.str_start[(self.err_help + 1) as usize] {
self.print_ln();
} else {
if i32::from(self.str_pool[(j + 1) as usize]) != 37 {
self.print_ln();
} else {
j = j + 1;
self.print_char(37);
}
}
}
j = j + 1;
}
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
self.print_nl(261);
self.print(286);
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
self.print_nl(261);
self.print(287);
self.print(s);
self.print_char(61);
self.print_int(n);
self.print_char(93);
self.help_ptr = 2;
self.help_line[1] = 288;
self.help_line[0] = 289;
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
self.print_nl(261);
self.print(290);
self.print(s);
self.print_char(41);
self.help_ptr = 1;
self.help_line[0] = 291;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(292);
self.help_ptr = 2;
self.help_line[1] = 293;
self.help_line[0] = 294;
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
if self.str_ptr == self.max_str_ptr {
if self.str_ptr == MAX_STRINGS {
self.overflow(258, MAX_STRINGS - self.init_str_ptr);
}
self.max_str_ptr = self.max_str_ptr + 1;
}
let t1 = self.str_ptr as usize;
self.str_ref[t1] = 1;
self.str_ptr = self.str_ptr + 1;
let t2 = self.str_ptr as usize;
let t3 = self.pool_ptr;
self.str_start[t2] = t3;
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

pub fn str_vs_str(&mut self, mut s: i32, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut j: i32 = Default::default();
let mut k: i32 = Default::default();
let mut ls: i32 = Default::default();
let mut lt: i32 = Default::default();
let mut l: i32 = Default::default();
ls = self.str_start[(s + 1) as usize] - self.str_start[s as usize];
lt = self.str_start[(t + 1) as usize] - self.str_start[t as usize];
if ls <= lt {
l = ls;
} else {
l = lt;
}
j = self.str_start[s as usize];
k = self.str_start[t as usize];
'exit_on1: {
while l > 0 {
if self.str_pool[j as usize] != self.str_pool[k as usize] {
result = i32::from(self.str_pool[j as usize]) - i32::from(self.str_pool[k as usize]);
break 'exit_on1;
}
j = j + 1;
k = k + 1;
l = l - 1;
}
result = ls - lt;
}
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
self.max_pool_ptr = 0;
self.max_str_ptr = 0;
self.str_start[0] = 0;
for t3 in 0..=255 { k = t3;
if (k < 32) || (k > 126) {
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
self.str_ref[g as usize] = MAX_STR_REF;
}
self.load_strings();
result = true;
result }

pub fn print_dd(&mut self, mut n: i32) {
n = n.abs() % 100;
self.print_char(48 + (n / 10));
self.print_char(48 + (n % 10));
}

pub fn pause_for_instructions(&mut self) {
if self.ok_to_interrupt {
self.interaction = ERROR_STOP_MODE;
if (self.selector == LOG_ONLY) || (self.selector == NO_PRINT) {
self.selector = self.selector + 1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(295);
self.help_ptr = 3;
self.help_line[2] = 296;
self.help_line[1] = 297;
self.help_line[0] = 298;
self.deletions_allowed = false;
self.error();
self.deletions_allowed = true;
self.interrupt = 0;
}
}

pub fn missing_err(&mut self, mut s: i32) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(299);
self.print(s);
self.print(300);
}

pub fn clear_arith(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(301);
self.help_ptr = 4;
self.help_line[3] = 302;
self.help_line[2] = 303;
self.help_line[1] = 304;
self.help_line[0] = 305;
self.error();
self.arith_error = false;
}

pub fn slow_add(&mut self, mut x: i32, mut y: i32) -> i32 {
let mut result: i32 = Default::default();
if x >= 0 {
if y <= (2147483647 - x) {
result = x + y;
} else {
self.arith_error = true;
result = 2147483647;
}
} else {
if (-y) <= (2147483647 + x) {
result = x + y;
} else {
self.arith_error = true;
result = -2147483647;
}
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

pub fn make_fraction(&mut self, mut p: i32, mut q: i32) -> i32 {
let mut result: i32 = Default::default();
let mut f: i32 = Default::default();
let mut n: i32 = Default::default();
let mut negative: bool = Default::default();
let mut be_careful: i32 = Default::default();
if p >= 0 {
negative = false;
} else {
p = -p;
negative = true;
}
if q <= 0 {
q = -q;
negative = !negative;
}
n = p / q;
p = p % q;
if n >= 8 {
self.arith_error = true;
if negative {
result = -2147483647;
} else {
result = 2147483647;
}
} else {
n = (n - 1) * 268435456;
f = 1;
loop {
be_careful = p - q;
p = be_careful + p;
if p >= 0 {
f = (f + f) + 1;
} else {
f = f + f;
p = p + q;
}
if f >= 268435456 { break; } }
be_careful = p - q;
if (be_careful + p) >= 0 {
f = f + 1;
}
if negative {
result = -(f + n);
} else {
result = f + n;
}
}
result }

pub fn take_fraction(&mut self, mut q: i32, mut f: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut negative: bool = Default::default();
let mut n: i32 = Default::default();
let mut be_careful: i32 = Default::default();
if f >= 0 {
negative = false;
} else {
f = -f;
negative = true;
}
if q < 0 {
q = -q;
negative = !negative;
}
if f < 268435456 {
n = 0;
} else {
n = f / 268435456;
f = f % 268435456;
if q <= (2147483647 / n) {
n = n * q;
} else {
self.arith_error = true;
n = 2147483647;
}
}
f = f + 268435456;
p = 134217728;
if q < 1073741824 {
loop {
if (f & 1 != 0) {
p = (p + q) / 2;
} else {
p = p / 2;
}
f = f / 2;
if f == 1 { break; } }
} else {
loop {
if (f & 1 != 0) {
p = p + ((q - p) / 2);
} else {
p = p / 2;
}
f = f / 2;
if f == 1 { break; } }
}
be_careful = n - 2147483647;
if (be_careful + p) > 0 {
self.arith_error = true;
n = 2147483647 - p;
}
if negative {
result = -(n + p);
} else {
result = n + p;
}
result }

pub fn take_scaled(&mut self, mut q: i32, mut f: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut negative: bool = Default::default();
let mut n: i32 = Default::default();
let mut be_careful: i32 = Default::default();
if f >= 0 {
negative = false;
} else {
f = -f;
negative = true;
}
if q < 0 {
q = -q;
negative = !negative;
}
if f < 65536 {
n = 0;
} else {
n = f / 65536;
f = f % 65536;
if q <= (2147483647 / n) {
n = n * q;
} else {
self.arith_error = true;
n = 2147483647;
}
}
f = f + 65536;
p = 32768;
if q < 1073741824 {
loop {
if (f & 1 != 0) {
p = (p + q) / 2;
} else {
p = p / 2;
}
f = f / 2;
if f == 1 { break; } }
} else {
loop {
if (f & 1 != 0) {
p = p + ((q - p) / 2);
} else {
p = p / 2;
}
f = f / 2;
if f == 1 { break; } }
}
be_careful = n - 2147483647;
if (be_careful + p) > 0 {
self.arith_error = true;
n = 2147483647 - p;
}
if negative {
result = -(n + p);
} else {
result = n + p;
}
result }

pub fn make_scaled(&mut self, mut p: i32, mut q: i32) -> i32 {
let mut result: i32 = Default::default();
let mut f: i32 = Default::default();
let mut n: i32 = Default::default();
let mut negative: bool = Default::default();
let mut be_careful: i32 = Default::default();
if p >= 0 {
negative = false;
} else {
p = -p;
negative = true;
}
if q <= 0 {
q = -q;
negative = !negative;
}
n = p / q;
p = p % q;
if n >= 32768 {
self.arith_error = true;
if negative {
result = -2147483647;
} else {
result = 2147483647;
}
} else {
n = (n - 1) * 65536;
f = 1;
loop {
be_careful = p - q;
p = be_careful + p;
if p >= 0 {
f = (f + f) + 1;
} else {
f = f + f;
p = p + q;
}
if f >= 65536 { break; } }
be_careful = p - q;
if (be_careful + p) >= 0 {
f = f + 1;
}
if negative {
result = -(f + n);
} else {
result = f + n;
}
}
result }

pub fn velocity(&mut self, mut st: i32, mut ct: i32, mut sf: i32, mut cf: i32, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut acc: i32 = Default::default();
let mut num: i32 = Default::default();
let mut denom: i32 = Default::default();
acc = self.take_fraction(st - (sf / 16), sf - (st / 16));
acc = self.take_fraction(acc, ct - cf);
num = 536870912 + self.take_fraction(acc, 379625062);
denom = (805306368 + self.take_fraction(ct, 497706707)) + self.take_fraction(cf, 307599661);
if t != 65536 {
num = self.make_scaled(num, t);
}
if (num / 4) >= denom {
result = 1073741824;
} else {
result = self.make_fraction(num, denom);
}
result }

pub fn ab_vs_cd(&mut self, mut a: i32, mut b: i32, mut c: i32, mut d: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
if a < 0 {
a = -a;
b = -b;
}
if c < 0 {
c = -c;
d = -d;
}
'exit_on1: {
if d <= 0 {
if b >= 0 {
if ((a == 0) || (b == 0)) && ((c == 0) || (d == 0)) {
result = 0;
break 'exit_on1;
} else {
result = 1;
break 'exit_on1;
}
}
if d == 0 {
if a == 0 {
result = 0;
break 'exit_on1;
} else {
result = -1;
break 'exit_on1;
}
}
q = a;
a = c;
c = q;
q = -b;
b = -d;
d = q;
} else {
if b <= 0 {
if b < 0 {
if a > 0 {
result = -1;
break 'exit_on1;
}
}
if c == 0 {
result = 0;
break 'exit_on1;
} else {
result = -1;
break 'exit_on1;
}
}
}
loop {
q = a / d;
r = c / b;
if q != r {
if q > r {
result = 1;
break 'exit_on1;
} else {
result = -1;
break 'exit_on1;
}
}
q = a % d;
r = c % b;
if r == 0 {
if q == 0 {
result = 0;
break 'exit_on1;
} else {
result = 1;
break 'exit_on1;
}
}
if q == 0 {
result = -1;
break 'exit_on1;
}
a = b;
b = q;
c = d;
d = r;
}
}
result }

pub fn floor_scaled(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut be_careful: i32 = Default::default();
if x >= 0 {
result = x - (x % 65536);
} else {
be_careful = x + 1;
result = ((x + ((-be_careful) % 65536)) + 1) - 65536;
}
result }

pub fn floor_unscaled(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut be_careful: i32 = Default::default();
if x >= 0 {
result = x / 65536;
} else {
be_careful = x + 1;
result = -(1 + ((-be_careful) / 65536));
}
result }

pub fn round_unscaled(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut be_careful: i32 = Default::default();
if x >= 32768 {
result = 1 + ((x - 32768) / 65536);
} else {
if x >= (-32768) {
result = 0;
} else {
be_careful = x + 1;
result = -(1 + (((-be_careful) - 32768) / 65536));
}
}
result }

pub fn round_fraction(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut be_careful: i32 = Default::default();
if x >= 2048 {
result = 1 + ((x - 2048) / 4096);
} else {
if x >= (-2048) {
result = 0;
} else {
be_careful = x + 1;
result = -(1 + (((-be_careful) - 2048) / 4096));
}
}
result }

pub fn square_rt(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut k: i32 = Default::default();
let mut y: i32 = Default::default();
let mut q: i32 = Default::default();
if x <= 0 {
if x < 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(306);
self.print_scaled(x);
self.print(307);
self.help_ptr = 2;
self.help_line[1] = 308;
self.help_line[0] = 309;
self.error();
}
result = 0;
} else {
k = 23;
q = 2;
while x < 536870912 {
k = k - 1;
x = ((x + x) + x) + x;
}
if x < 1073741824 {
y = 0;
} else {
x = x - 1073741824;
y = 1;
}
loop {
x = x + x;
y = y + y;
if x >= 1073741824 {
x = x - 1073741824;
y = y + 1;
}
x = x + x;
y = (y + y) - q;
q = q + q;
if x >= 1073741824 {
x = x - 1073741824;
y = y + 1;
}
if y > q {
y = y - q;
q = q + 2;
} else {
if y <= 0 {
q = q - 2;
y = y + q;
}
}
k = k - 1;
if k == 0 { break; } }
result = q / 2;
}
result }

pub fn pyth_add(&mut self, mut a: i32, mut b: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut big: bool = Default::default();
a = a.abs();
b = b.abs();
if a < b {
r = b;
b = a;
a = r;
}
if b > 0 {
if a < 536870912 {
big = false;
} else {
a = a / 4;
b = b / 4;
big = true;
}
'done_on1: {
loop {
r = self.make_fraction(b, a);
r = self.take_fraction(r, r);
if r == 0 {
break 'done_on1;
}
r = self.make_fraction(r, 1073741824 + r);
a = a + self.take_fraction(a + a, r);
b = self.take_fraction(b, r);
}
}
if big {
if a < 536870912 {
a = ((a + a) + a) + a;
} else {
self.arith_error = true;
a = 2147483647;
}
}
}
result = a;
result }

pub fn pyth_sub(&mut self, mut a: i32, mut b: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut big: bool = Default::default();
a = a.abs();
b = b.abs();
if a <= b {
if a < b {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(310);
self.print_scaled(a);
self.print(311);
self.print_scaled(b);
self.print(307);
self.help_ptr = 2;
self.help_line[1] = 308;
self.help_line[0] = 309;
self.error();
}
a = 0;
} else {
if a < 1073741824 {
big = false;
} else {
a = a / 2;
b = b / 2;
big = true;
}
'done_on3: {
loop {
r = self.make_fraction(b, a);
r = self.take_fraction(r, r);
if r == 0 {
break 'done_on3;
}
r = self.make_fraction(r, 1073741824 - r);
a = a - self.take_fraction(a + a, r);
b = self.take_fraction(b, r);
}
}
if big {
a = a + a;
}
}
result = a;
result }

pub fn m_log(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut y: i32 = Default::default();
let mut z: i32 = Default::default();
let mut k: i32 = Default::default();
if x <= 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(312);
self.print_scaled(x);
self.print(307);
self.help_ptr = 2;
self.help_line[1] = 313;
self.help_line[0] = 309;
self.error();
result = 0;
} else {
y = (1302456956 + 4) - 100;
z = 27595 + 6553600;
while x < 1073741824 {
x = x + x;
y = y - 93032639;
z = z - 48782;
}
y = y + (z / 65536);
k = 2;
while x > (1073741824 + 4) {
z = ((x - 1) / self.two_to_the[k as usize]) + 1;
while x < (1073741824 + z) {
z = (z + 1) / 2;
k = k + 1;
}
y = y + self.spec_log[(k - 1) as usize];
x = x - z;
}
result = y / 8;
}
result }

pub fn m_exp(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut k: i32 = Default::default();
let mut y: i32 = Default::default();
let mut z: i32 = Default::default();
if x > 174436200 {
self.arith_error = true;
result = 2147483647;
} else {
if x < (-197694359) {
result = 0;
} else {
if x <= 0 {
z = -(8 * x);
y = 1048576;
} else {
if x <= 127919879 {
z = 1023359037 - (8 * x);
} else {
z = 8 * (174436200 - x);
}
y = 2147483647;
}
k = 1;
while z > 0 {
while z >= self.spec_log[(k - 1) as usize] {
z = z - self.spec_log[(k - 1) as usize];
y = (y - 1) - ((y - self.two_to_the[(k - 1) as usize]) / self.two_to_the[k as usize]);
}
k = k + 1;
}
if x <= 127919879 {
result = (y + 8) / 16;
} else {
result = y;
}
}
}
result }

pub fn n_arg(&mut self, mut x: i32, mut y: i32) -> i32 {
let mut result: i32 = Default::default();
let mut z: i32 = Default::default();
let mut t: i32 = Default::default();
let mut k: i32 = Default::default();
let mut octant: i32 = Default::default();
if x >= 0 {
octant = FIRST_OCTANT;
} else {
x = -x;
octant = FIRST_OCTANT + NEGATE_X;
}
if y < 0 {
y = -y;
octant = octant + NEGATE_Y;
}
if x < y {
t = y;
y = x;
x = t;
octant = octant + SWITCH_X_AND_Y;
}
if x == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(314);
self.help_ptr = 2;
self.help_line[1] = 315;
self.help_line[0] = 309;
self.error();
result = 0;
} else {
while x >= 536870912 {
x = x / 2;
y = y / 2;
}
z = 0;
if y > 0 {
while x < 268435456 {
x = x + x;
y = y + y;
}
k = 0;
loop {
y = y + y;
k = k + 1;
if y > x {
z = z + self.spec_atan[(k - 1) as usize];
t = x;
x = x + (y / self.two_to_the[(k + k) as usize]);
y = y - t;
}
if k == 15 { break; } }
loop {
y = y + y;
k = k + 1;
if y > x {
z = z + self.spec_atan[(k - 1) as usize];
y = y - x;
}
if k == 26 { break; } }
}
match octant {
1 => { // first_octant
result = z;
}
5 => { // second_octant
result = 94371840 - z;
}
6 => { // third_octant
result = 94371840 + z;
}
2 => { // fourth_octant
result = 188743680 - z;
}
4 => { // fifth_octant
result = z - 188743680;
}
8 => { // sixth_octant
result = (-z) - 94371840;
}
7 => { // seventh_octant
result = z - 94371840;
}
3 => { // eighth_octant
result = -z;
}
_ => {
}
}
}
result }

pub fn n_sin_cos(&mut self, mut z: i32) {
let mut k: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut t: i32 = Default::default();
while z < 0 {
z = z + 377487360;
}
z = z % 377487360;
q = z / 47185920;
z = z % 47185920;
x = 268435456;
y = x;
if !(q & 1 != 0) {
z = 47185920 - z;
}
k = 1;
while z > 0 {
if z >= self.spec_atan[(k - 1) as usize] {
z = z - self.spec_atan[(k - 1) as usize];
t = x;
x = t + (y / self.two_to_the[k as usize]);
y = y - (t / self.two_to_the[k as usize]);
}
k = k + 1;
}
if y < 0 {
y = 0;
}
match q {
0 => { // 0
}
1 => { // 1
t = x;
x = y;
y = t;
}
2 => { // 2
t = x;
x = -y;
y = t;
}
3 => { // 3
x = -x;
}
4 => { // 4
x = -x;
y = -y;
}
5 => { // 5
t = x;
x = -y;
y = -t;
}
6 => { // 6
t = x;
x = y;
y = -t;
}
7 => { // 7
y = -y;
}
_ => {
}
}
r = self.pyth_add(x, y);
self.n_cos = self.make_fraction(x, r);
self.n_sin = self.make_fraction(y, r);
}

pub fn new_randoms(&mut self) {
let mut k: i32 = Default::default();
let mut x: i32 = Default::default();
for t1 in 0..=23 { k = t1;
x = self.randoms[k as usize] - self.randoms[(k + 31) as usize];
if x < 0 {
x = x + 268435456;
}
self.randoms[k as usize] = x;
}
for t3 in 24..=54 { k = t3;
x = self.randoms[k as usize] - self.randoms[(k - 24) as usize];
if x < 0 {
x = x + 268435456;
}
self.randoms[k as usize] = x;
}
self.j_random = 54;
}

pub fn init_randoms(&mut self, mut seed: i32) {
let mut j: i32 = Default::default();
let mut jj: i32 = Default::default();
let mut k: i32 = Default::default();
let mut i: i32 = Default::default();
j = seed.abs();
while j >= 268435456 {
j = j / 2;
}
k = 1;
for t1 in 0..=54 { i = t1;
jj = k;
k = j - k;
j = jj;
if k < 0 {
k = k + 268435456;
}
self.randoms[((i * 21) % 55) as usize] = j;
}
self.new_randoms();
self.new_randoms();
self.new_randoms();
}

pub fn unif_rand(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
let mut y: i32 = Default::default();
if self.j_random == 0 {
self.new_randoms();
} else {
self.j_random = self.j_random - 1;
}
y = self.take_fraction(x.abs(), self.randoms[self.j_random as usize]);
if y == x.abs() {
result = 0;
} else {
if x > 0 {
result = y;
} else {
result = -y;
}
}
result }

pub fn norm_rand(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut x: i32 = Default::default();
let mut u: i32 = Default::default();
let mut l: i32 = Default::default();
loop {
loop {
if self.j_random == 0 {
self.new_randoms();
} else {
self.j_random = self.j_random - 1;
}
x = self.take_fraction(112429, self.randoms[self.j_random as usize] - 134217728);
if self.j_random == 0 {
self.new_randoms();
} else {
self.j_random = self.j_random - 1;
}
u = self.randoms[self.j_random as usize];
if x.abs() < u { break; } }
x = self.make_fraction(x, u);
l = 139548960 - self.m_log(u);
if self.ab_vs_cd(1024, l, x, x) >= 0 { break; } }
result = x;
result }

pub fn print_capsule(&mut self) {
self.print_char(40);
self.print_exp(self.g_pointer, 0);
self.print_char(41);
}

pub fn show_token_list(&mut self, mut p: i32, mut q: i32, mut l: i32, mut null_tally: i32) {
let mut class: i32 = Default::default();
let mut c: i32 = Default::default();
let mut r: i32 = Default::default();
let mut v: i32 = Default::default();
class = PERCENT_CLASS;
self.tally = null_tally;
'exit_on1: {
while (p != MEM_MIN) && (self.tally < l) {
if p == q {
self.first_count = self.tally;
self.trick_count = ((self.tally + 1) + ERROR_LINE) - HALF_ERROR_LINE;
if self.trick_count < ERROR_LINE {
self.trick_count = ERROR_LINE;
}
}
c = LETTER_CLASS;
if (p < MEM_MIN) || (p > self.mem_end) {
self.print(493);
break 'exit_on1;
}
if p < self.hi_mem_min {
if self.mem[p as usize].b1() == TOKEN {
if self.mem[p as usize].b0() == KNOWN {
if class == DIGIT_CLASS {
self.print_char(32);
}
v = self.mem[(p + 1) as usize].int();
if v < 0 {
if class == LEFT_BRACKET_CLASS {
self.print_char(32);
}
self.print_char(91);
self.print_scaled(v);
self.print_char(93);
c = RIGHT_BRACKET_CLASS;
} else {
self.print_scaled(v);
c = DIGIT_CLASS;
}
} else {
if self.mem[p as usize].b0() != STRING_TYPE {
self.print(496);
} else {
self.print_char(34);
self.slow_print(self.mem[(p + 1) as usize].int());
self.print_char(34);
c = STRING_CLASS;
}
}
} else {
if ((self.mem[p as usize].b1() != CAPSULE) || (self.mem[p as usize].b0() < VACUOUS)) || (self.mem[p as usize].b0() > INDEPENDENT) {
self.print(496);
} else {
self.g_pointer = p;
self.print_capsule();
c = RIGHT_PAREN_CLASS;
}
}
} else {
r = self.mem[p as usize].lh();
if r >= (((HASH_BASE + HASH_SIZE) + 12) + 1) {
if r < ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) {
self.print(498);
r = r - (((HASH_BASE + HASH_SIZE) + 12) + 1);
} else {
if r < (((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE) {
self.print(499);
r = r - ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE);
} else {
self.print(500);
r = r - (((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE);
}
}
self.print_int(r);
self.print_char(41);
c = RIGHT_PAREN_CLASS;
} else {
if r < 1 {
if r == 0 {
if class == LEFT_BRACKET_CLASS {
self.print_char(32);
}
self.print(497);
c = RIGHT_BRACKET_CLASS;
} else {
self.print(494);
}
} else {
r = self.hash[(r - 1) as usize].rh();
if (r < 0) || (r >= self.str_ptr) {
self.print(495);
} else {
c = self.char_class[usize::from(self.str_pool[self.str_start[r as usize] as usize])];
if c == class {
match c {
9 => { // letter_class
self.print_char(46);
}
5 | 6 | 7 | 8 => { // 5, 6, 7, 8
}
_ => {
self.print_char(32);
}
}
}
self.slow_print(r);
}
}
}
}
class = c;
p = self.mem[p as usize].rh();
}
if p != MEM_MIN {
self.print(492);
}
}
}

pub fn runaway(&mut self) {
if self.scanner_status > FLUSHING {
self.print_nl(637);
match self.scanner_status {
3 => { // absorbing
self.print(638);
}
4 | 5 => { // var_defining, op_defining
self.print(639);
}
6 => { // loop_defining
self.print(640);
}
_ => {
}
}
self.print_ln();
self.show_token_list(self.mem[(3000000 - 2) as usize].rh(), MEM_MIN, ERROR_LINE - 10, 0);
}
}

pub fn get_avail(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.avail;
if p != MEM_MIN {
self.avail = self.mem[self.avail as usize].rh();
} else {
if self.mem_end < MEM_MAX {
self.mem_end = self.mem_end + 1;
p = self.mem_end;
} else {
self.hi_mem_min = self.hi_mem_min - 1;
p = self.hi_mem_min;
if self.hi_mem_min <= self.lo_mem_max {
self.runaway();
self.overflow(316, (MEM_MAX + 1) - MEM_MIN);
}
}
}
self.mem[p as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
result = p;
result }

pub fn get_node(&mut self, mut s: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
let mut tt: i32 = Default::default();
'exit_on1: {
'found_on1: {
'restart_again1: loop {
p = self.rover;
loop {
q = p + self.mem[p as usize].lh();
while self.mem[q as usize].rh() == 268435455 {
t = self.mem[(q + 1) as usize].rh();
tt = self.mem[(q + 1) as usize].lh();
if q == self.rover {
self.rover = t;
}
self.mem[(t + 1) as usize].set_lh(tt);
self.mem[(tt + 1) as usize].set_rh(t);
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
let t5 = (self.rover + 1) as usize;
self.mem[t5].set_lh(t);
let t6 = (t + 1) as usize;
let t7 = self.rover;
self.mem[t6].set_rh(t7);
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
if (self.lo_mem_max + 2) <= (MEM_MIN + 268435455) {
if (self.hi_mem_min - self.lo_mem_max) >= 1998 {
t = self.lo_mem_max + 1000;
} else {
t = (self.lo_mem_max + 1) + ((self.hi_mem_min - self.lo_mem_max) / 2);
}
if t > (MEM_MIN + 268435455) {
t = MEM_MIN + 268435455;
}
p = self.mem[(self.rover + 1) as usize].lh();
q = self.lo_mem_max;
self.mem[(p + 1) as usize].set_rh(q);
let t10 = (self.rover + 1) as usize;
self.mem[t10].set_lh(q);
let t11 = (q + 1) as usize;
let t12 = self.rover;
self.mem[t11].set_rh(t12);
self.mem[(q + 1) as usize].set_lh(p);
self.mem[q as usize].set_rh(268435455);
let t15 = q as usize;
let t16 = t - self.lo_mem_max;
self.mem[t15].set_lh(t16);
self.lo_mem_max = t;
let t17 = self.lo_mem_max as usize;
self.mem[t17].set_rh(MEM_MIN);
let t18 = self.lo_mem_max as usize;
self.mem[t18].set_lh(MEM_MIN);
self.rover = q;
continue 'restart_again1;
}
}
break; }
self.overflow(316, (MEM_MAX + 1) - MEM_MIN);
}
self.mem[r as usize].set_rh(MEM_MIN);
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

pub fn flush_list(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
if p >= self.hi_mem_min {
if p != 3000000 {
r = p;
'done_on1: {
loop {
q = r;
r = self.mem[r as usize].rh();
self.dyn_used = self.dyn_used - 1;
if r < self.hi_mem_min {
break 'done_on1;
}
if r == 3000000 { break; } }
}
let t2 = q as usize;
let t3 = self.avail;
self.mem[t2].set_rh(t3);
self.avail = p;
}
}
}

pub fn flush_node_list(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
while p != MEM_MIN {
q = p;
p = self.mem[p as usize].rh();
if q < self.hi_mem_min {
self.free_node(q, 2);
} else {
let t1 = q as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = q;
self.dyn_used = self.dyn_used - 1;
}
}
}

pub fn print_op(&mut self, mut c: i32) {
if c <= NUMERIC_TYPE {
self.print_type(c);
} else {
match c {
30 => { // true_code
self.print(348);
}
31 => { // false_code
self.print(349);
}
32 => { // null_picture_code
self.print(350);
}
33 => { // null_pen_code
self.print(351);
}
34 => { // job_name_op
self.print(352);
}
35 => { // read_string_op
self.print(353);
}
36 => { // pen_circle
self.print(354);
}
37 => { // normal_deviate
self.print(355);
}
38 => { // odd_op
self.print(356);
}
39 => { // known_op
self.print(357);
}
40 => { // unknown_op
self.print(358);
}
41 => { // not_op
self.print(359);
}
42 => { // decimal
self.print(360);
}
43 => { // reverse
self.print(361);
}
44 => { // make_path_op
self.print(362);
}
45 => { // make_pen_op
self.print(363);
}
46 => { // total_weight_op
self.print(364);
}
47 => { // oct_op
self.print(365);
}
48 => { // hex_op
self.print(366);
}
49 => { // ascii_op
self.print(367);
}
50 => { // char_op
self.print(368);
}
51 => { // length_op
self.print(369);
}
52 => { // turning_op
self.print(370);
}
53 => { // x_part
self.print(371);
}
54 => { // y_part
self.print(372);
}
55 => { // xx_part
self.print(373);
}
56 => { // xy_part
self.print(374);
}
57 => { // yx_part
self.print(375);
}
58 => { // yy_part
self.print(376);
}
59 => { // sqrt_op
self.print(377);
}
60 => { // m_exp_op
self.print(378);
}
61 => { // m_log_op
self.print(379);
}
62 => { // sin_d_op
self.print(380);
}
63 => { // cos_d_op
self.print(381);
}
64 => { // floor_op
self.print(382);
}
65 => { // uniform_deviate
self.print(383);
}
66 => { // char_exists_op
self.print(384);
}
67 => { // angle_op
self.print(385);
}
68 => { // cycle_op
self.print(386);
}
69 => { // plus
self.print_char(43);
}
70 => { // minus
self.print_char(45);
}
71 => { // times
self.print_char(42);
}
72 => { // over
self.print_char(47);
}
73 => { // pythag_add
self.print(387);
}
74 => { // pythag_sub
self.print(311);
}
75 => { // or_op
self.print(388);
}
76 => { // and_op
self.print(389);
}
77 => { // less_than
self.print_char(60);
}
78 => { // less_or_equal
self.print(390);
}
79 => { // greater_than
self.print_char(62);
}
80 => { // greater_or_equal
self.print(391);
}
81 => { // equal_to
self.print_char(61);
}
82 => { // unequal_to
self.print(392);
}
83 => { // concatenate
self.print(38);
}
84 => { // rotated_by
self.print(393);
}
85 => { // slanted_by
self.print(394);
}
86 => { // scaled_by
self.print(395);
}
87 => { // shifted_by
self.print(396);
}
88 => { // transformed_by
self.print(397);
}
89 => { // x_scaled
self.print(398);
}
90 => { // y_scaled
self.print(399);
}
91 => { // z_scaled
self.print(400);
}
92 => { // intersect
self.print(401);
}
94 => { // substring_of
self.print(402);
}
95 => { // subpath_of
self.print(403);
}
96 => { // direction_time_of
self.print(404);
}
97 => { // point_of
self.print(405);
}
98 => { // precontrol_of
self.print(406);
}
99 => { // postcontrol_of
self.print(407);
}
100 => { // pen_offset_of
self.print(408);
}
_ => {
self.print(409);
}
}
}
}

pub fn fix_date_and_time(&mut self) {
self.sys_time = 12 * 60;
self.sys_day = 4;
self.sys_month = 7;
self.sys_year = 1776;
let t1 = (TIME - 1) as usize;
let t2 = self.sys_time * 65536;
self.internal[t1] = t2;
let t3 = (DAY - 1) as usize;
let t4 = self.sys_day * 65536;
self.internal[t3] = t4;
let t5 = (MONTH - 1) as usize;
let t6 = self.sys_month * 65536;
self.internal[t5] = t6;
let t7 = (YEAR - 1) as usize;
let t8 = self.sys_year * 65536;
self.internal[t7] = t8;
}

pub fn id_lookup(&mut self, mut j: i32, mut l: i32) -> i32 {
let mut result: i32 = Default::default();
let mut h: i32 = Default::default();
let mut p: i32 = Default::default();
let mut k: i32 = Default::default();
'found_on1: {
if l == 1 {
p = i32::from(self.buffer[j as usize]) + 1;
self.hash[(p - 1) as usize].set_rh(p - 1);
break 'found_on1;
}
h = i32::from(self.buffer[j as usize]);
for t3 in j + 1..=(j + l) - 1 { k = t3;
h = (h + h) + i32::from(self.buffer[k as usize]);
while h >= HASH_PRIME {
h = h - HASH_PRIME;
}
}
p = h + HASH_BASE;
loop {
if self.hash[(p - 1) as usize].rh() > 0 {
if (self.str_start[(self.hash[(p - 1) as usize].rh() + 1) as usize] - self.str_start[self.hash[(p - 1) as usize].rh() as usize]) == l {
if self.str_eq_buf(self.hash[(p - 1) as usize].rh(), j) {
break 'found_on1;
}
}
}
if self.hash[(p - 1) as usize].lh() == 0 {
if self.hash[(p - 1) as usize].rh() > 0 {
loop {
if self.hash_used == HASH_BASE {
self.overflow(457, HASH_SIZE);
}
self.hash_used = self.hash_used - 1;
if self.hash[(self.hash_used - 1) as usize].rh() == 0 { break; } }
let t4 = (p - 1) as usize;
let t5 = self.hash_used;
self.hash[t4].set_lh(t5);
p = self.hash_used;
}
if (self.pool_ptr + l) > self.max_pool_ptr {
if (self.pool_ptr + l) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = self.pool_ptr + l;
}
for t6 in j..=(j + l) - 1 { k = t6;
let t7 = self.pool_ptr as usize;
let t8 = self.buffer[k as usize];
self.str_pool[t7] = t8;
self.pool_ptr = self.pool_ptr + 1;
}
let t9 = self.make_string();
let t10 = (p - 1) as usize;
self.hash[t10].set_rh(t9);
let t11 = self.hash[(p - 1) as usize].rh() as usize;
self.str_ref[t11] = MAX_STR_REF;
self.st_count = self.st_count + 1;
break 'found_on1;
}
p = self.hash[(p - 1) as usize].lh();
}
}
result = p;
result }

pub fn primitive(&mut self, mut s: i32, mut c: i32, mut o: i32) {
let mut k: i32 = Default::default();
let mut j: i32 = Default::default();
let mut l: i32 = Default::default();
k = self.str_start[s as usize];
l = self.str_start[(s + 1) as usize] - k;
for t1 in 0..=l - 1 { j = t1;
let t2 = j as usize;
let t3 = self.str_pool[(k + j) as usize];
self.buffer[t2] = t3;
}
self.cur_sym = self.id_lookup(0, l);
if s >= 256 {
self.flush_string(self.str_ptr - 1);
let t4 = (self.cur_sym - 1) as usize;
self.hash[t4].set_rh(s);
}
let t5 = (self.cur_sym - 1) as usize;
self.eqtb[t5].set_lh(c);
let t6 = (self.cur_sym - 1) as usize;
self.eqtb[t6].set_rh(o);
}

pub fn new_num_tok(&mut self, mut v: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(TOKEN_NODE_SIZE);
self.mem[(p + 1) as usize].set_int(v);
self.mem[p as usize].set_b0(KNOWN);
self.mem[p as usize].set_b1(TOKEN);
result = p;
result }

pub fn token_recycle(&mut self) {
self.recycle_value(self.g_pointer);
}

pub fn flush_token_list(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
while p != MEM_MIN {
q = p;
p = self.mem[p as usize].rh();
if q >= self.hi_mem_min {
let t1 = q as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = q;
self.dyn_used = self.dyn_used - 1;
} else {
match self.mem[q as usize].b0() {
1 | 2 | 16 => { // vacuous, boolean_type, known
}
4 => { // string_type
if self.str_ref[self.mem[(q + 1) as usize].int() as usize] < MAX_STR_REF {
if self.str_ref[self.mem[(q + 1) as usize].int() as usize] > 1 {
let t3 = self.mem[(q + 1) as usize].int() as usize;
let t4 = self.str_ref[self.mem[(q + 1) as usize].int() as usize] - 1;
self.str_ref[t3] = t4;
} else {
self.flush_string(self.mem[(q + 1) as usize].int());
}
}
}
3 | 5 | 7 | 12 | 10 | 6 | 9 | 8 | 11 | 14 | 13 | 17 | 18 | 19 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path, pen_type, path_type, future_pen, picture_type, pair_type, transform_type, dependent, proto_dependent, independent
self.g_pointer = q;
self.token_recycle();
}
_ => {
self.confusion(491);
}
}
self.free_node(q, TOKEN_NODE_SIZE);
}
}
}

pub fn delete_mac_ref(&mut self, mut p: i32) {
if self.mem[p as usize].lh() == MEM_MIN {
self.flush_token_list(p);
} else {
let t1 = p as usize;
let t2 = self.mem[p as usize].lh() - 1;
self.mem[t1].set_lh(t2);
}
}

pub fn print_cmd_mod(&mut self, mut c: i32, mut m: i32) {
match c {
18 => { // add_to_command
self.print(462);
}
77 => { // assignment
self.print(461);
}
59 => { // at_least
self.print(464);
}
72 => { // at_token
self.print(463);
}
79 => { // bchar_label
self.print(460);
}
32 => { // begin_group
self.print(465);
}
81 => { // colon
self.print(58);
}
82 => { // comma
self.print(44);
}
57 => { // controls
self.print(466);
}
19 => { // cull_command
self.print(467);
}
60 => { // curl_command
self.print(468);
}
27 => { // delimiters
self.print(469);
}
11 => { // display_command
self.print(470);
}
80 => { // double_colon
self.print(459);
}
84 => { // end_group
self.print(453);
}
26 => { // every_job_command
self.print(471);
}
6 => { // exit_test
self.print(472);
}
9 => { // expand_after
self.print(473);
}
70 => { // from_token
self.print(474);
}
73 => { // in_window
self.print(475);
}
13 => { // interim_command
self.print(476);
}
46 => { // left_brace
self.print(123);
}
63 => { // left_bracket
self.print(91);
}
14 => { // let_command
self.print(477);
}
15 => { // new_internal
self.print(478);
}
69 => { // of_token
self.print(479);
}
28 => { // open_window
self.print(480);
}
47 => { // path_join
self.print(409);
}
24 => { // random_seed
self.print(481);
}
7 => { // relax
self.print_char(92);
}
65 => { // right_brace
self.print(125);
}
64 => { // right_bracket
self.print(93);
}
12 => { // save_command
self.print(482);
}
8 => { // scan_tokens
self.print(483);
}
83 => { // semicolon
self.print(59);
}
17 => { // ship_out_command
self.print(484);
}
78 => { // skip_to
self.print(485);
}
74 => { // step_token
self.print(486);
}
35 => { // str_op
self.print(487);
}
58 => { // tension
self.print(488);
}
71 => { // to_token
self.print(489);
}
75 => { // until_token
self.print(490);
}
16 => { // macro_def
if m <= VAR_DEF {
if m == START_DEF {
self.print(654);
} else {
if m < START_DEF {
self.print(454);
} else {
self.print(655);
}
}
} else {
if m == SECONDARY_PRIMARY_MACRO {
self.print(656);
} else {
if m == TERTIARY_SECONDARY_MACRO {
self.print(657);
} else {
self.print(658);
}
}
}
}
4 => { // iteration
if m <= START_FOREVER {
if m == START_FOREVER {
self.print(661);
} else {
self.print(455);
}
} else {
if m == (((HASH_BASE + HASH_SIZE) + 12) + 1) {
self.print(659);
} else {
self.print(660);
}
}
}
61 => { // macro_special
match m {
1 => { // macro_prefix
self.print(663);
}
2 => { // macro_at
self.print_char(64);
}
3 => { // macro_suffix
self.print(664);
}
_ => {
self.print(662);
}
}
}
56 => { // param_type
if m >= (((HASH_BASE + HASH_SIZE) + 12) + 1) {
if m == (((HASH_BASE + HASH_SIZE) + 12) + 1) {
self.print(675);
} else {
if m == ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) {
self.print(676);
} else {
self.print(677);
}
}
} else {
if m < SECONDARY_MACRO {
self.print(678);
} else {
if m == SECONDARY_MACRO {
self.print(679);
} else {
self.print(680);
}
}
}
}
3 => { // input
if m == 0 {
self.print(690);
} else {
self.print(616);
}
}
1 | 2 => { // if_test, fi_or_else
match m {
1 => { // if_code
self.print(717);
}
2 => { // fi_code
self.print(452);
}
3 => { // else_code
self.print(718);
}
_ => {
self.print(719);
}
}
}
33 | 34 | 37 | 55 | 45 | 50 | 36 | 43 | 54 | 48 | 51 | 52 => { // nullary, unary, primary_binary, secondary_binary, tertiary_binary, expression_binary, cycle, plus_or_minus, slash, ampersand, equals, and_command
self.print_op(m);
}
30 => { // type_name
self.print_type(m);
}
85 => { // stop
if m == 0 {
self.print(912);
} else {
self.print(913);
}
}
23 => { // mode_command
match m {
0 => { // batch_mode
self.print(273);
}
1 => { // nonstop_mode
self.print(274);
}
2 => { // scroll_mode
self.print(275);
}
_ => {
self.print(919);
}
}
}
21 => { // protection_command
if m == 0 {
self.print(920);
} else {
self.print(921);
}
}
22 => { // show_command
match m {
0 => { // show_token_code
self.print(935);
}
1 => { // show_stats_code
self.print(936);
}
2 => { // show_code
self.print(937);
}
3 => { // show_var_code
self.print(938);
}
_ => {
self.print(939);
}
}
}
31 | 62 => { // left_delimiter, right_delimiter
if c == LEFT_DELIMITER {
self.print(942);
} else {
self.print(943);
}
self.print(944);
self.slow_print(self.hash[(m - 1) as usize].rh());
}
41 => { // tag_token
if m == MEM_MIN {
self.print(945);
} else {
self.print(946);
}
}
10 => { // defined_macro
self.print(947);
}
53 | 44 | 49 => { // secondary_primary_macro, tertiary_secondary_macro, expression_tertiary_macro
self.print_cmd_mod(MACRO_DEF, c);
self.print(948);
self.print_ln();
self.show_token_list(self.mem[self.mem[m as usize].rh() as usize].rh(), MEM_MIN, 1000, 0);
}
5 => { // repeat_loop
self.print(949);
}
40 => { // internal_quantity
self.slow_print(self.int_name[(m - 1) as usize]);
}
68 => { // thing_to_add
if m == CONTOUR_CODE {
self.print(956);
} else {
if m == DOUBLE_PATH_CODE {
self.print(957);
} else {
self.print(958);
}
}
}
66 => { // with_option
if m == PEN_TYPE {
self.print(959);
} else {
self.print(960);
}
}
67 => { // cull_op
if m == DROP_CODE {
self.print(961);
} else {
self.print(962);
}
}
25 => { // message_command
if m < ERR_MESSAGE_CODE {
self.print(992);
} else {
if m == ERR_MESSAGE_CODE {
self.print(993);
} else {
self.print(994);
}
}
}
20 => { // tfm_command
match m {
0 => { // char_list_code
self.print(1004);
}
1 => { // lig_table_code
self.print(1005);
}
2 => { // extensible_code
self.print(1006);
}
3 => { // header_byte_code
self.print(1007);
}
_ => {
self.print(1008);
}
}
}
76 => { // lig_kern_token
match m {
0 => { // 0
self.print(1026);
}
1 => { // 1
self.print(1027);
}
2 => { // 2
self.print(1029);
}
3 => { // 3
self.print(1031);
}
5 => { // 5
self.print(1028);
}
6 => { // 6
self.print(1030);
}
7 => { // 7
self.print(1032);
}
11 => { // 11
self.print(1033);
}
_ => {
self.print(1034);
}
}
}
29 => { // special_command
if m == KNOWN {
self.print(1059);
} else {
self.print(1058);
}
}
_ => {
self.print(602);
}
}
}

pub fn show_macro(&mut self, mut p: i32, mut q: i32, mut l: i32) {
let mut r: i32 = Default::default();
p = self.mem[p as usize].rh();
'exit_on1: {
while self.mem[p as usize].lh() > TEXT_MACRO {
r = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(MEM_MIN);
self.show_token_list(p, MEM_MIN, l, 0);
self.mem[p as usize].set_rh(r);
p = r;
if l > 0 {
l = l - self.tally;
} else {
break 'exit_on1;
}
}
self.tally = 0;
match self.mem[p as usize].lh() {
0 => { // general_macro
self.print(501);
}
1 | 2 | 3 => { // primary_macro, secondary_macro, tertiary_macro
self.print_char(60);
self.print_cmd_mod(PARAM_TYPE, self.mem[p as usize].lh());
self.print(502);
}
4 => { // expr_macro
self.print(503);
}
5 => { // of_macro
self.print(504);
}
6 => { // suffix_macro
self.print(505);
}
7 => { // text_macro
self.print(506);
}
_ => {
}
}
self.show_token_list(self.mem[p as usize].rh(), q, l - self.tally, 0);
}
}

pub fn init_big_node(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
s = self.big_node_size[(self.mem[p as usize].b0() - TRANSFORM_TYPE) as usize];
q = self.get_node(s);
loop {
s = s - 2;
if self.serial_no > (2147483647 - S_SCALE) {
self.overflow(587, self.serial_no / S_SCALE);
}
self.mem[(q + s) as usize].set_b0(INDEPENDENT);
self.serial_no = self.serial_no + S_SCALE;
let t2 = ((q + s) + 1) as usize;
let t3 = self.serial_no;
self.mem[t2].set_int(t3);
self.mem[(q + s) as usize].set_b1((s / 2) + X_PART_SECTOR);
self.mem[(q + s) as usize].set_rh(MEM_MIN);
if s == 0 { break; } }
self.mem[q as usize].set_rh(p);
self.mem[(p + 1) as usize].set_int(q);
}

pub fn id_transform(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
p = self.get_node(VALUE_NODE_SIZE);
self.mem[p as usize].set_b0(TRANSFORM_TYPE);
self.mem[p as usize].set_b1(CAPSULE);
self.mem[(p + 1) as usize].set_int(MEM_MIN);
self.init_big_node(p);
q = self.mem[(p + 1) as usize].int();
r = q + TRANSFORM_NODE_SIZE;
loop {
r = r - 2;
self.mem[r as usize].set_b0(KNOWN);
self.mem[(r + 1) as usize].set_int(0);
if r == q { break; } }
self.mem[((q + 4) + 1) as usize].set_int(65536);
self.mem[((q + 10) + 1) as usize].set_int(65536);
result = p;
result }

pub fn new_root(&mut self, mut x: i32) {
let mut p: i32 = Default::default();
p = self.get_node(VALUE_NODE_SIZE);
self.mem[p as usize].set_b0(UNDEFINED);
self.mem[p as usize].set_b1(ROOT);
self.mem[p as usize].set_rh(x);
self.eqtb[(x - 1) as usize].set_rh(p);
}

pub fn print_variable_name(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
'exit_on1: {
while self.mem[p as usize].b1() >= X_PART_SECTOR {
match self.mem[p as usize].b1() {
5 => { // x_part_sector
self.print_char(120);
}
6 => { // y_part_sector
self.print_char(121);
}
7 => { // xx_part_sector
self.print(509);
}
8 => { // xy_part_sector
self.print(510);
}
9 => { // yx_part_sector
self.print(511);
}
10 => { // yy_part_sector
self.print(512);
}
11 => { // capsule
self.print(513);
self.print_int(p - MEM_MIN);
break 'exit_on1;
}
_ => {
}
}
self.print(514);
p = self.mem[(p - (2 * (self.mem[p as usize].b1() - X_PART_SECTOR))) as usize].rh();
}
q = MEM_MIN;
while self.mem[p as usize].b1() > SAVED_ROOT {
'found_on2: {
if self.mem[p as usize].b1() == SUBSCR {
r = self.new_num_tok(self.mem[(p + 2) as usize].int());
loop {
p = self.mem[p as usize].rh();
if self.mem[p as usize].b1() == ATTR { break; } }
} else {
if self.mem[p as usize].b1() == STRUCTURED_ROOT {
p = self.mem[p as usize].rh();
break 'found_on2;
} else {
if self.mem[p as usize].b1() != ATTR {
self.confusion(508);
}
r = self.get_avail();
let t3 = r as usize;
let t4 = self.mem[(p + 2) as usize].lh();
self.mem[t3].set_lh(t4);
}
}
self.mem[r as usize].set_rh(q);
q = r;
}
p = self.mem[(p + 2) as usize].rh();
}
r = self.get_avail();
let t6 = r as usize;
let t7 = self.mem[p as usize].rh();
self.mem[t6].set_lh(t7);
self.mem[r as usize].set_rh(q);
if self.mem[p as usize].b1() == SAVED_ROOT {
self.print(507);
}
self.show_token_list(r, MEM_MIN, 2147483647, self.tally);
self.flush_token_list(r);
}
}

pub fn interesting(&mut self, mut p: i32) -> bool {
let mut result: bool = Default::default();
let mut t: i32 = Default::default();
if self.internal[(TRACING_CAPSULES - 1) as usize] > 0 {
result = true;
} else {
t = self.mem[p as usize].b1();
if t >= X_PART_SECTOR {
if t != CAPSULE {
t = self.mem[self.mem[(p - (2 * (t - X_PART_SECTOR))) as usize].rh() as usize].b1();
}
}
result = t != CAPSULE;
}
result }

pub fn new_structure(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
match self.mem[p as usize].b1() {
0 => { // root
q = self.mem[p as usize].rh();
r = self.get_node(VALUE_NODE_SIZE);
self.eqtb[(q - 1) as usize].set_rh(r);
}
3 => { // subscr
q = p;
loop {
q = self.mem[q as usize].rh();
if self.mem[q as usize].b1() == ATTR { break; } }
q = self.mem[(q + 2) as usize].rh();
r = q + 1;
loop {
q = r;
r = self.mem[r as usize].rh();
if r == p { break; } }
r = self.get_node(SUBSCR_NODE_SIZE);
self.mem[q as usize].set_rh(r);
let t3 = (r + 2) as usize;
let t4 = self.mem[(p + 2) as usize].int();
self.mem[t3].set_int(t4);
}
4 => { // attr
q = self.mem[(p + 2) as usize].rh();
r = self.mem[(q + 1) as usize].lh();
loop {
q = r;
r = self.mem[r as usize].rh();
if r == p { break; } }
r = self.get_node(ATTR_NODE_SIZE);
self.mem[q as usize].set_rh(r);
let t6 = (r + 2) as usize;
let t7 = self.mem[(p + 2) as usize];
self.mem[t6] = t7;
if self.mem[(p + 2) as usize].lh() == COLLECTIVE_SUBSCRIPT {
q = self.mem[(p + 2) as usize].rh() + 1;
while self.mem[q as usize].rh() != p {
q = self.mem[q as usize].rh();
}
self.mem[q as usize].set_rh(r);
}
}
_ => {
self.confusion(515);
}
}
let t9 = r as usize;
let t10 = self.mem[p as usize].rh();
self.mem[t9].set_rh(t10);
self.mem[r as usize].set_b0(STRUCTURED);
let t12 = r as usize;
let t13 = self.mem[p as usize].b1();
self.mem[t12].set_b1(t13);
self.mem[(r + 1) as usize].set_lh(p);
self.mem[p as usize].set_b1(STRUCTURED_ROOT);
q = self.get_node(ATTR_NODE_SIZE);
self.mem[p as usize].set_rh(q);
self.mem[(r + 1) as usize].set_rh(q);
self.mem[(q + 2) as usize].set_rh(r);
self.mem[q as usize].set_b0(UNDEFINED);
self.mem[q as usize].set_b1(ATTR);
self.mem[q as usize].set_rh((((MEM_MIN + 3) + 10) + 2) + 2);
self.mem[(q + 2) as usize].set_lh(COLLECTIVE_SUBSCRIPT);
result = r;
result }

pub fn find_variable(&mut self, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut rr: i32 = Default::default();
let mut ss: i32 = Default::default();
let mut n: i32 = Default::default();
let mut save_word: Word = Default::default();
p = self.mem[t as usize].lh();
t = self.mem[t as usize].rh();
'exit_on1: {
if (self.eqtb[(p - 1) as usize].lh() % OUTER_TAG) != TAG_TOKEN {
result = MEM_MIN;
break 'exit_on1;
}
if self.eqtb[(p - 1) as usize].rh() == MEM_MIN {
self.new_root(p);
}
p = self.eqtb[(p - 1) as usize].rh();
pp = p;
while t != MEM_MIN {
if self.mem[pp as usize].b0() != STRUCTURED {
if self.mem[pp as usize].b0() > STRUCTURED {
result = MEM_MIN;
break 'exit_on1;
}
ss = self.new_structure(pp);
if p == pp {
p = ss;
}
pp = ss;
}
if self.mem[p as usize].b0() != STRUCTURED {
p = self.new_structure(p);
}
if t < self.hi_mem_min {
n = self.mem[(t + 1) as usize].int();
pp = self.mem[self.mem[(pp + 1) as usize].lh() as usize].rh();
q = self.mem[self.mem[(p + 1) as usize].lh() as usize].rh();
save_word = self.mem[(q + 2) as usize];
self.mem[(q + 2) as usize].set_int(2147483647);
s = p + 1;
loop {
r = s;
s = self.mem[s as usize].rh();
if n <= self.mem[(s + 2) as usize].int() { break; } }
if n == self.mem[(s + 2) as usize].int() {
p = s;
} else {
p = self.get_node(SUBSCR_NODE_SIZE);
self.mem[r as usize].set_rh(p);
self.mem[p as usize].set_rh(s);
self.mem[(p + 2) as usize].set_int(n);
self.mem[p as usize].set_b1(SUBSCR);
self.mem[p as usize].set_b0(UNDEFINED);
}
self.mem[(q + 2) as usize] = save_word;
} else {
n = self.mem[t as usize].lh();
ss = self.mem[(pp + 1) as usize].lh();
loop {
rr = ss;
ss = self.mem[ss as usize].rh();
if n <= self.mem[(ss + 2) as usize].lh() { break; } }
if n < self.mem[(ss + 2) as usize].lh() {
qq = self.get_node(ATTR_NODE_SIZE);
self.mem[rr as usize].set_rh(qq);
self.mem[qq as usize].set_rh(ss);
self.mem[(qq + 2) as usize].set_lh(n);
self.mem[qq as usize].set_b1(ATTR);
self.mem[qq as usize].set_b0(UNDEFINED);
self.mem[(qq + 2) as usize].set_rh(pp);
ss = qq;
}
if p == pp {
p = ss;
pp = ss;
} else {
pp = ss;
s = self.mem[(p + 1) as usize].lh();
loop {
r = s;
s = self.mem[s as usize].rh();
if n <= self.mem[(s + 2) as usize].lh() { break; } }
if n == self.mem[(s + 2) as usize].lh() {
p = s;
} else {
q = self.get_node(ATTR_NODE_SIZE);
self.mem[r as usize].set_rh(q);
self.mem[q as usize].set_rh(s);
self.mem[(q + 2) as usize].set_lh(n);
self.mem[q as usize].set_b1(ATTR);
self.mem[q as usize].set_b0(UNDEFINED);
self.mem[(q + 2) as usize].set_rh(p);
p = q;
}
}
}
t = self.mem[t as usize].rh();
}
if self.mem[pp as usize].b0() >= STRUCTURED {
if self.mem[pp as usize].b0() == STRUCTURED {
pp = self.mem[(pp + 1) as usize].lh();
} else {
result = MEM_MIN;
break 'exit_on1;
}
}
if self.mem[p as usize].b0() == STRUCTURED {
p = self.mem[(p + 1) as usize].lh();
}
if self.mem[p as usize].b0() == UNDEFINED {
if self.mem[pp as usize].b0() == UNDEFINED {
self.mem[pp as usize].set_b0(NUMERIC_TYPE);
self.mem[(pp + 1) as usize].set_int(MEM_MIN);
}
let t23 = p as usize;
let t24 = self.mem[pp as usize].b0();
self.mem[t23].set_b0(t24);
self.mem[(p + 1) as usize].set_int(MEM_MIN);
}
result = p;
}
result }

pub fn print_path(&mut self, mut h: i32, mut s: i32, mut nuline: bool) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
self.print_diagnostic(517, s, nuline);
self.print_ln();
p = h;
'done_on1: {
loop {
q = self.mem[p as usize].rh();
if (p == MEM_MIN) || (q == MEM_MIN) {
self.print_nl(259);
break 'done_on1;
}
self.print_two(self.mem[(p + 1) as usize].int(), self.mem[(p + 2) as usize].int());
'done1_on2: {
match self.mem[p as usize].b1() {
0 => { // endpoint
if self.mem[p as usize].b0() == OPEN {
self.print(518);
}
if (self.mem[q as usize].b0() != ENDPOINT) || (q != h) {
q = MEM_MIN;
}
break 'done1_on2;
}
1 => { // explicit
self.print(524);
self.print_two(self.mem[(p + 5) as usize].int(), self.mem[(p + 6) as usize].int());
self.print(523);
if self.mem[q as usize].b0() != EXPLICIT {
self.print(525);
} else {
self.print_two(self.mem[(q + 3) as usize].int(), self.mem[(q + 4) as usize].int());
}
break 'done1_on2;
}
4 => { // open
if (self.mem[p as usize].b0() != EXPLICIT) && (self.mem[p as usize].b0() != OPEN) {
self.print(518);
}
}
3 | 2 => { // curl, given
if self.mem[p as usize].b0() == OPEN {
self.print(525);
}
if self.mem[p as usize].b1() == CURL {
self.print(521);
self.print_scaled(self.mem[(p + 5) as usize].int());
} else {
self.n_sin_cos(self.mem[(p + 5) as usize].int());
self.print_char(123);
self.print_scaled(self.n_cos);
self.print_char(44);
self.print_scaled(self.n_sin);
}
self.print_char(125);
}
_ => {
self.print(259);
}
}
if self.mem[q as usize].b0() <= EXPLICIT {
self.print(519);
} else {
if (self.mem[(p + 6) as usize].int() != 65536) || (self.mem[(q + 4) as usize].int() != 65536) {
self.print(522);
if self.mem[(p + 6) as usize].int() < 0 {
self.print(464);
}
self.print_scaled(self.mem[(p + 6) as usize].int().abs());
if self.mem[(p + 6) as usize].int() != self.mem[(q + 4) as usize].int() {
self.print(523);
if self.mem[(q + 4) as usize].int() < 0 {
self.print(464);
}
self.print_scaled(self.mem[(q + 4) as usize].int().abs());
}
}
}
}
p = q;
if (p != h) || (self.mem[h as usize].b0() != ENDPOINT) {
self.print_nl(520);
if self.mem[p as usize].b0() == GIVEN {
self.n_sin_cos(self.mem[(p + 3) as usize].int());
self.print_char(123);
self.print_scaled(self.n_cos);
self.print_char(44);
self.print_scaled(self.n_sin);
self.print_char(125);
} else {
if self.mem[p as usize].b0() == CURL {
self.print(521);
self.print_scaled(self.mem[(p + 3) as usize].int());
self.print_char(125);
}
}
}
if p == h { break; } }
if self.mem[h as usize].b0() != ENDPOINT {
self.print(386);
}
}
self.end_diagnostic(true);
}

pub fn print_weight(&mut self, mut q: i32, mut x_off: i32) {
let mut w: i32 = Default::default();
let mut m: i32 = Default::default();
let mut d: i32 = Default::default();
d = self.mem[q as usize].lh() - 0;
w = d % 8;
m = (d / 8) - self.mem[(self.cur_edges + 3) as usize].lh();
if self.file_offset > (MAX_PRINT_LINE - 9) {
self.print_nl(32);
} else {
self.print_char(32);
}
self.print_int(m + x_off);
while w > ZERO_W {
self.print_char(43);
w = w - 1;
}
while w < ZERO_W {
self.print_char(45);
w = w + 1;
}
}

pub fn print_edges(&mut self, mut s: i32, mut nuline: bool, mut x_off: i32, mut y_off: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut n: i32 = Default::default();
self.print_diagnostic(532, s, nuline);
p = self.mem[self.cur_edges as usize].lh();
n = self.mem[(self.cur_edges + 1) as usize].rh() - ZERO_FIELD;
while p != self.cur_edges {
q = self.mem[(p + 1) as usize].lh();
r = self.mem[(p + 1) as usize].rh();
if (q > (MEM_MIN + 1)) || (r != 3000000) {
self.print_nl(533);
self.print_int(n + y_off);
self.print_char(58);
while q > (MEM_MIN + 1) {
self.print_weight(q, x_off);
q = self.mem[q as usize].rh();
}
self.print(534);
while r != 3000000 {
self.print_weight(r, x_off);
r = self.mem[r as usize].rh();
}
}
p = self.mem[p as usize].lh();
n = n - 1;
}
self.end_diagnostic(true);
}

pub fn unskew(&mut self, mut x: i32, mut y: i32, mut octant: i32) {
match octant {
1 => { // first_octant
self.cur_x = x + y;
self.cur_y = y;
}
5 => { // second_octant
self.cur_x = y;
self.cur_y = x + y;
}
6 => { // third_octant
self.cur_x = -y;
self.cur_y = x + y;
}
2 => { // fourth_octant
self.cur_x = (-x) - y;
self.cur_y = y;
}
4 => { // fifth_octant
self.cur_x = (-x) - y;
self.cur_y = -y;
}
8 => { // sixth_octant
self.cur_x = -y;
self.cur_y = (-x) - y;
}
7 => { // seventh_octant
self.cur_x = y;
self.cur_y = (-x) - y;
}
3 => { // eighth_octant
self.cur_x = x + y;
self.cur_y = -y;
}
_ => {
}
}
}

pub fn print_pen(&mut self, mut p: i32, mut s: i32, mut nuline: bool) {
let mut nothing_printed: bool = Default::default();
let mut k: i32 = Default::default();
let mut h: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
self.print_diagnostic(569, s, nuline);
nothing_printed = true;
self.print_ln();
for t1 in 1..=8 { k = t1;
self.octant = self.octant_code[(k - 1) as usize];
h = p + self.octant;
n = self.mem[h as usize].lh();
w = self.mem[h as usize].rh();
if !(k & 1 != 0) {
w = self.mem[w as usize].lh();
}
for t2 in 1..=n + 1 { m = t2;
if (k & 1 != 0) {
ww = self.mem[w as usize].rh();
} else {
ww = self.mem[w as usize].lh();
}
if (self.mem[(ww + 1) as usize].int() != self.mem[(w + 1) as usize].int()) || (self.mem[(ww + 2) as usize].int() != self.mem[(w + 2) as usize].int()) {
if nothing_printed {
nothing_printed = false;
} else {
self.print_nl(571);
}
self.unskew(self.mem[(ww + 1) as usize].int(), self.mem[(ww + 2) as usize].int(), self.octant);
self.print_two(self.cur_x, self.cur_y);
}
w = ww;
}
}
if nothing_printed {
w = self.mem[(p + FIRST_OCTANT) as usize].rh();
self.print_two(self.mem[(w + 1) as usize].int() + self.mem[(w + 2) as usize].int(), self.mem[(w + 2) as usize].int());
}
self.print_nl(570);
self.end_diagnostic(true);
}

pub fn print_dependency(&mut self, mut p: i32, mut t: i32) {
let mut v: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut q: i32 = Default::default();
pp = p;
'exit_on1: {
loop {
v = self.mem[(p + 1) as usize].int().abs();
q = self.mem[p as usize].lh();
if q == MEM_MIN {
if (v != 0) || (p == pp) {
if self.mem[(p + 1) as usize].int() > 0 {
if p != pp {
self.print_char(43);
}
}
self.print_scaled(self.mem[(p + 1) as usize].int());
}
break 'exit_on1;
}
if self.mem[(p + 1) as usize].int() < 0 {
self.print_char(45);
} else {
if p != pp {
self.print_char(43);
}
}
if t == DEPENDENT {
v = self.round_fraction(v);
}
if v != 65536 {
self.print_scaled(v);
}
if self.mem[q as usize].b0() != INDEPENDENT {
self.confusion(588);
}
self.print_variable_name(q);
v = self.mem[(q + 1) as usize].int() % S_SCALE;
while v > 0 {
self.print(589);
v = v - 2;
}
p = self.mem[p as usize].rh();
}
}
}

pub fn print_dp(&mut self, mut t: i32, mut p: i32, mut verbosity: i32) {
let mut q: i32 = Default::default();
q = self.mem[p as usize].rh();
if (self.mem[q as usize].lh() == MEM_MIN) || (verbosity > 0) {
self.print_dependency(p, t);
} else {
self.print(764);
}
}

pub fn stash_cur_exp(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
match self.cur_type {
3 | 5 | 7 | 12 | 10 | 13 | 14 | 17 | 18 | 19 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path, transform_type, pair_type, dependent, proto_dependent, independent
p = self.cur_exp;
}
_ => {
p = self.get_node(VALUE_NODE_SIZE);
self.mem[p as usize].set_b1(CAPSULE);
let t2 = p as usize;
let t3 = self.cur_type;
self.mem[t2].set_b0(t3);
let t4 = (p + 1) as usize;
let t5 = self.cur_exp;
self.mem[t4].set_int(t5);
}
}
self.cur_type = VACUOUS;
self.mem[p as usize].set_rh(MEM_MIN + 1);
result = p;
result }

pub fn unstash_cur_exp(&mut self, mut p: i32) {
self.cur_type = self.mem[p as usize].b0();
match self.cur_type {
3 | 5 | 7 | 12 | 10 | 13 | 14 | 17 | 18 | 19 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path, transform_type, pair_type, dependent, proto_dependent, independent
self.cur_exp = p;
}
_ => {
self.cur_exp = self.mem[(p + 1) as usize].int();
self.free_node(p, VALUE_NODE_SIZE);
}
}
}

pub fn print_exp(&mut self, mut p: i32, mut verbosity: i32) {
let mut restore_cur_exp: bool = Default::default();
let mut t: i32 = Default::default();
let mut v: i32 = Default::default();
let mut q: i32 = Default::default();
if p != MEM_MIN {
restore_cur_exp = false;
} else {
p = self.stash_cur_exp();
restore_cur_exp = true;
}
t = self.mem[p as usize].b0();
if t < DEPENDENT {
v = self.mem[(p + 1) as usize].int();
} else {
if t < INDEPENDENT {
v = self.mem[(p + 1) as usize].rh();
}
}
match t {
1 => { // vacuous
self.print(324);
}
2 => { // boolean_type
if v == TRUE_CODE {
self.print(348);
} else {
self.print(349);
}
}
3 | 5 | 7 | 12 | 10 | 15 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path, numeric_type
self.print_type(t);
if v != MEM_MIN {
self.print_char(32);
while (self.mem[v as usize].b1() == CAPSULE) && (v != p) {
v = self.mem[(v + 1) as usize].int();
}
self.print_variable_name(v);
}
}
4 => { // string_type
self.print_char(34);
self.slow_print(v);
self.print_char(34);
}
6 | 8 | 9 | 11 => { // pen_type, future_pen, path_type, picture_type
if verbosity <= 1 {
self.print_type(t);
} else {
if self.selector == TERM_AND_LOG {
if self.internal[(TRACING_ONLINE - 1) as usize] <= 0 {
self.selector = TERM_ONLY;
self.print_type(t);
self.print(762);
self.selector = TERM_AND_LOG;
}
}
match t {
6 => { // pen_type
self.print_pen(v, 285, false);
}
8 => { // future_pen
self.print_path(v, 763, false);
}
9 => { // path_type
self.print_path(v, 285, false);
}
11 => { // picture_type
self.cur_edges = v;
self.print_edges(285, false, 0, 0);
}
_ => {
}
}
}
}
13 | 14 => { // transform_type, pair_type
if v == MEM_MIN {
self.print_type(t);
} else {
self.print_char(40);
q = v + self.big_node_size[(t - TRANSFORM_TYPE) as usize];
loop {
if self.mem[v as usize].b0() == KNOWN {
self.print_scaled(self.mem[(v + 1) as usize].int());
} else {
if self.mem[v as usize].b0() == INDEPENDENT {
self.print_variable_name(v);
} else {
self.print_dp(self.mem[v as usize].b0(), self.mem[(v + 1) as usize].rh(), verbosity);
}
}
v = v + 2;
if v != q {
self.print_char(44);
}
if v == q { break; } }
self.print_char(41);
}
}
16 => { // known
self.print_scaled(v);
}
17 | 18 => { // dependent, proto_dependent
self.print_dp(t, v, verbosity);
}
19 => { // independent
self.print_variable_name(p);
}
_ => {
self.confusion(761);
}
}
if restore_cur_exp {
self.unstash_cur_exp(p);
}
}

pub fn disp_err(&mut self, mut p: i32, mut s: i32) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(765);
self.print_exp(p, 1);
if s != 285 {
self.print_nl(261);
self.print(s);
}
}

pub fn p_plus_fq(&mut self, mut p: i32, mut f: i32, mut q: i32, mut t: i32, mut tt: i32) -> i32 {
let mut result: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut threshold: i32 = Default::default();
let mut v: i32 = Default::default();
if t == DEPENDENT {
threshold = FRACTION_THRESHOLD;
} else {
threshold = SCALED_THRESHOLD;
}
r = 3000000 - 1;
pp = self.mem[p as usize].lh();
qq = self.mem[q as usize].lh();
'done_on1: {
loop {
if pp == qq {
if pp == MEM_MIN {
break 'done_on1;
} else {
if tt == DEPENDENT {
v = self.mem[(p + 1) as usize].int() + self.take_fraction(f, self.mem[(q + 1) as usize].int());
} else {
v = self.mem[(p + 1) as usize].int() + self.take_scaled(f, self.mem[(q + 1) as usize].int());
}
self.mem[(p + 1) as usize].set_int(v);
s = p;
p = self.mem[p as usize].rh();
if v.abs() < threshold {
self.free_node(s, DEP_NODE_SIZE);
} else {
if v.abs() >= 626349397 {
if self.watch_coefs {
self.mem[qq as usize].set_b0(INDEPENDENT_NEEDING_FIX);
self.fix_needed = true;
}
}
self.mem[r as usize].set_rh(s);
r = s;
}
pp = self.mem[p as usize].lh();
q = self.mem[q as usize].rh();
qq = self.mem[q as usize].lh();
}
} else {
if self.mem[(pp + 1) as usize].int() < self.mem[(qq + 1) as usize].int() {
if tt == DEPENDENT {
v = self.take_fraction(f, self.mem[(q + 1) as usize].int());
} else {
v = self.take_scaled(f, self.mem[(q + 1) as usize].int());
}
if v.abs() > (threshold / 2) {
s = self.get_node(DEP_NODE_SIZE);
self.mem[s as usize].set_lh(qq);
self.mem[(s + 1) as usize].set_int(v);
if v.abs() >= 626349397 {
if self.watch_coefs {
self.mem[qq as usize].set_b0(INDEPENDENT_NEEDING_FIX);
self.fix_needed = true;
}
}
self.mem[r as usize].set_rh(s);
r = s;
}
q = self.mem[q as usize].rh();
qq = self.mem[q as usize].lh();
} else {
self.mem[r as usize].set_rh(p);
r = p;
p = self.mem[p as usize].rh();
pp = self.mem[p as usize].lh();
}
}
}
}
if t == DEPENDENT {
let t12 = { let t10 = self.mem[(p + 1) as usize].int(); let t11 = self.take_fraction(self.mem[(q + 1) as usize].int(), f); self.slow_add(t10, t11) };
let t13 = (p + 1) as usize;
self.mem[t13].set_int(t12);
} else {
let t16 = { let t14 = self.mem[(p + 1) as usize].int(); let t15 = self.take_scaled(self.mem[(q + 1) as usize].int(), f); self.slow_add(t14, t15) };
let t17 = (p + 1) as usize;
self.mem[t17].set_int(t16);
}
self.mem[r as usize].set_rh(p);
self.dep_final = p;
result = self.mem[(3000000 - 1) as usize].rh();
result }

pub fn p_over_v(&mut self, mut p: i32, mut v: i32, mut t0: i32, mut t1: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut w: i32 = Default::default();
let mut threshold: i32 = Default::default();
let mut scaling_down: bool = Default::default();
if t0 != t1 {
scaling_down = true;
} else {
scaling_down = false;
}
if t1 == DEPENDENT {
threshold = HALF_FRACTION_THRESHOLD;
} else {
threshold = HALF_SCALED_THRESHOLD;
}
r = 3000000 - 1;
while self.mem[p as usize].lh() != MEM_MIN {
if scaling_down {
if v.abs() < 524288 {
w = self.make_scaled(self.mem[(p + 1) as usize].int(), v * 4096);
} else {
w = { let t1 = self.round_fraction(self.mem[(p + 1) as usize].int()); let t2 = v; self.make_scaled(t1, t2) };
}
} else {
w = self.make_scaled(self.mem[(p + 1) as usize].int(), v);
}
if w.abs() <= threshold {
s = self.mem[p as usize].rh();
self.free_node(p, DEP_NODE_SIZE);
p = s;
} else {
if w.abs() >= 626349397 {
self.fix_needed = true;
let t3 = self.mem[p as usize].lh() as usize;
self.mem[t3].set_b0(INDEPENDENT_NEEDING_FIX);
}
self.mem[r as usize].set_rh(p);
r = p;
self.mem[(p + 1) as usize].set_int(w);
p = self.mem[p as usize].rh();
}
}
self.mem[r as usize].set_rh(p);
let t7 = self.make_scaled(self.mem[(p + 1) as usize].int(), v);
let t8 = (p + 1) as usize;
self.mem[t8].set_int(t7);
result = self.mem[(3000000 - 1) as usize].rh();
result }

pub fn val_too_big(&mut self, mut x: i32) {
if self.internal[(WARNING_CHECK - 1) as usize] > 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(590);
self.print_scaled(x);
self.print_char(41);
self.help_ptr = 4;
self.help_line[3] = 591;
self.help_line[2] = 592;
self.help_line[1] = 593;
self.help_line[0] = 594;
self.error();
}
}

pub fn make_known(&mut self, mut p: i32, mut q: i32) {
let mut t: i32 = Default::default();
let t1 = (self.mem[q as usize].rh() + 1) as usize;
let t2 = self.mem[(p + 1) as usize].lh();
self.mem[t1].set_lh(t2);
let t3 = self.mem[(p + 1) as usize].lh() as usize;
let t4 = self.mem[q as usize].rh();
self.mem[t3].set_rh(t4);
t = self.mem[p as usize].b0();
self.mem[p as usize].set_b0(KNOWN);
let t6 = (p + 1) as usize;
let t7 = self.mem[(q + 1) as usize].int();
self.mem[t6].set_int(t7);
self.free_node(q, DEP_NODE_SIZE);
if self.mem[(p + 1) as usize].int().abs() >= 268435456 {
self.val_too_big(self.mem[(p + 1) as usize].int());
}
if self.internal[(TRACING_EQUATIONS - 1) as usize] > 0 {
if self.interesting(p) {
self.begin_diagnostic();
self.print_nl(595);
self.print_variable_name(p);
self.print_char(61);
self.print_scaled(self.mem[(p + 1) as usize].int());
self.end_diagnostic(false);
}
}
if self.cur_exp == p {
if self.cur_type == t {
self.cur_type = KNOWN;
self.cur_exp = self.mem[(p + 1) as usize].int();
self.free_node(p, VALUE_NODE_SIZE);
}
}
}

pub fn fix_dependencies(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut x: i32 = Default::default();
r = self.mem[((MEM_MIN + 3) + 10) as usize].rh();
s = MEM_MIN;
while r != ((MEM_MIN + 3) + 10) {
t = r;
r = t + 1;
'done_on1: {
loop {
q = self.mem[r as usize].rh();
x = self.mem[q as usize].lh();
if x == MEM_MIN {
break 'done_on1;
}
if self.mem[x as usize].b0() <= INDEPENDENT_BEING_FIXED {
if self.mem[x as usize].b0() < INDEPENDENT_BEING_FIXED {
p = self.get_avail();
self.mem[p as usize].set_rh(s);
s = p;
self.mem[s as usize].set_lh(x);
self.mem[x as usize].set_b0(INDEPENDENT_BEING_FIXED);
}
let t5 = (q + 1) as usize;
let t6 = self.mem[(q + 1) as usize].int() / 4;
self.mem[t5].set_int(t6);
if self.mem[(q + 1) as usize].int() == 0 {
let t7 = r as usize;
let t8 = self.mem[q as usize].rh();
self.mem[t7].set_rh(t8);
self.free_node(q, DEP_NODE_SIZE);
q = r;
}
}
r = q;
}
}
r = self.mem[q as usize].rh();
if q == self.mem[(t + 1) as usize].rh() {
self.make_known(t, q);
}
}
while s != MEM_MIN {
p = self.mem[s as usize].rh();
x = self.mem[s as usize].lh();
let t9 = s as usize;
let t10 = self.avail;
self.mem[t9].set_rh(t10);
self.avail = s;
self.dyn_used = self.dyn_used - 1;
s = p;
self.mem[x as usize].set_b0(INDEPENDENT);
let t12 = (x + 1) as usize;
let t13 = self.mem[(x + 1) as usize].int() + 2;
self.mem[t12].set_int(t13);
}
self.fix_needed = false;
}

pub fn toss_knot_list(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = p;
loop {
r = self.mem[q as usize].rh();
self.free_node(q, KNOT_NODE_SIZE);
q = r;
if q == p { break; } }
}

pub fn toss_edges(&mut self, mut h: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.mem[h as usize].rh();
while q != h {
self.flush_list(self.mem[(q + 1) as usize].rh());
if self.mem[(q + 1) as usize].lh() > (MEM_MIN + 1) {
self.flush_list(self.mem[(q + 1) as usize].lh());
}
p = q;
q = self.mem[q as usize].rh();
self.free_node(p, ROW_NODE_SIZE);
}
self.free_node(h, EDGE_HEADER_SIZE);
}

pub fn toss_pen(&mut self, mut p: i32) {
let mut k: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
if p != (MEM_MIN + 3) {
for t1 in 1..=8 { k = t1;
w = self.mem[(p + k) as usize].rh();
loop {
ww = self.mem[w as usize].rh();
self.free_node(w, COORD_NODE_SIZE);
w = ww;
if w == self.mem[(p + k) as usize].rh() { break; } }
}
self.free_node(p, PEN_NODE_SIZE);
}
}

pub fn ring_delete(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
q = self.mem[(p + 1) as usize].int();
if q != MEM_MIN {
if q != p {
while self.mem[(q + 1) as usize].int() != p {
q = self.mem[(q + 1) as usize].int();
}
let t1 = (q + 1) as usize;
let t2 = self.mem[(p + 1) as usize].int();
self.mem[t1].set_int(t2);
}
}
}

pub fn recycle_value(&mut self, mut p: i32) {
let mut t: i32 = Default::default();
let mut v: i32 = Default::default();
let mut vv: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut pp: i32 = Default::default();
t = self.mem[p as usize].b0();
if t < DEPENDENT {
v = self.mem[(p + 1) as usize].int();
}
match t {
0 | 1 | 2 | 16 | 15 => { // undefined, vacuous, boolean_type, known, numeric_type
}
3 | 5 | 7 | 12 | 10 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path
self.ring_delete(p);
}
4 => { // string_type
if self.str_ref[v as usize] < MAX_STR_REF {
if self.str_ref[v as usize] > 1 {
let t1 = v as usize;
let t2 = self.str_ref[v as usize] - 1;
self.str_ref[t1] = t2;
} else {
self.flush_string(v);
}
}
}
6 => { // pen_type
if self.mem[v as usize].lh() == MEM_MIN {
self.toss_pen(v);
} else {
let t3 = v as usize;
let t4 = self.mem[v as usize].lh() - 1;
self.mem[t3].set_lh(t4);
}
}
9 | 8 => { // path_type, future_pen
self.toss_knot_list(v);
}
11 => { // picture_type
self.toss_edges(v);
}
14 | 13 => { // pair_type, transform_type
if v != MEM_MIN {
q = v + self.big_node_size[(t - TRANSFORM_TYPE) as usize];
loop {
q = q - 2;
self.recycle_value(q);
if q == v { break; } }
self.free_node(v, self.big_node_size[(t - TRANSFORM_TYPE) as usize]);
}
}
17 | 18 => { // dependent, proto_dependent
q = self.mem[(p + 1) as usize].rh();
while self.mem[q as usize].lh() != MEM_MIN {
q = self.mem[q as usize].rh();
}
let t5 = self.mem[(p + 1) as usize].lh() as usize;
let t6 = self.mem[q as usize].rh();
self.mem[t5].set_rh(t6);
let t7 = (self.mem[q as usize].rh() + 1) as usize;
let t8 = self.mem[(p + 1) as usize].lh();
self.mem[t7].set_lh(t8);
self.mem[q as usize].set_rh(MEM_MIN);
self.flush_node_list(self.mem[(p + 1) as usize].rh());
}
19 => { // independent
self.max_c[(DEPENDENT - DEPENDENT) as usize] = 0;
self.max_c[(PROTO_DEPENDENT - DEPENDENT) as usize] = 0;
self.max_link[(DEPENDENT - DEPENDENT) as usize] = MEM_MIN;
self.max_link[(PROTO_DEPENDENT - DEPENDENT) as usize] = MEM_MIN;
q = self.mem[((MEM_MIN + 3) + 10) as usize].rh();
while q != ((MEM_MIN + 3) + 10) {
s = q + 1;
'done_on14: {
loop {
r = self.mem[s as usize].rh();
if self.mem[r as usize].lh() == MEM_MIN {
break 'done_on14;
}
if self.mem[r as usize].lh() != p {
s = r;
} else {
t = self.mem[q as usize].b0();
let t15 = s as usize;
let t16 = self.mem[r as usize].rh();
self.mem[t15].set_rh(t16);
self.mem[r as usize].set_lh(q);
if self.mem[(r + 1) as usize].int().abs() > self.max_c[(t - DEPENDENT) as usize] {
if self.max_c[(t - DEPENDENT) as usize] > 0 {
let t18 = self.max_ptr[(t - DEPENDENT) as usize] as usize;
let t19 = self.max_link[(t - DEPENDENT) as usize];
self.mem[t18].set_rh(t19);
let t20 = (t - DEPENDENT) as usize;
let t21 = self.max_ptr[(t - DEPENDENT) as usize];
self.max_link[t20] = t21;
}
let t22 = (t - DEPENDENT) as usize;
let t23 = self.mem[(r + 1) as usize].int().abs();
self.max_c[t22] = t23;
self.max_ptr[(t - DEPENDENT) as usize] = r;
} else {
let t25 = r as usize;
let t26 = self.max_link[(t - DEPENDENT) as usize];
self.mem[t25].set_rh(t26);
self.max_link[(t - DEPENDENT) as usize] = r;
}
}
}
}
q = self.mem[r as usize].rh();
}
if (self.max_c[(DEPENDENT - DEPENDENT) as usize] > 0) || (self.max_c[(PROTO_DEPENDENT - DEPENDENT) as usize] > 0) {
if (self.max_c[(DEPENDENT - DEPENDENT) as usize] / 4096) >= self.max_c[(PROTO_DEPENDENT - DEPENDENT) as usize] {
t = DEPENDENT;
} else {
t = PROTO_DEPENDENT;
}
s = self.max_ptr[(t - DEPENDENT) as usize];
pp = self.mem[s as usize].lh();
v = self.mem[(s + 1) as usize].int();
if t == DEPENDENT {
self.mem[(s + 1) as usize].set_int(-268435456);
} else {
self.mem[(s + 1) as usize].set_int(-65536);
}
r = self.mem[(pp + 1) as usize].rh();
self.mem[s as usize].set_rh(r);
while self.mem[r as usize].lh() != MEM_MIN {
r = self.mem[r as usize].rh();
}
q = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(MEM_MIN);
let t32 = (q + 1) as usize;
let t33 = self.mem[(pp + 1) as usize].lh();
self.mem[t32].set_lh(t33);
let t34 = self.mem[(pp + 1) as usize].lh() as usize;
self.mem[t34].set_rh(q);
if self.serial_no > (2147483647 - S_SCALE) {
self.overflow(587, self.serial_no / S_SCALE);
}
self.mem[pp as usize].set_b0(INDEPENDENT);
self.serial_no = self.serial_no + S_SCALE;
let t36 = (pp + 1) as usize;
let t37 = self.serial_no;
self.mem[t36].set_int(t37);
if self.cur_exp == pp {
if self.cur_type == t {
self.cur_type = INDEPENDENT;
}
}
if self.internal[(TRACING_EQUATIONS - 1) as usize] > 0 {
if self.interesting(p) {
self.begin_diagnostic();
self.print_nl(767);
if v > 0 {
self.print_char(45);
}
if t == DEPENDENT {
vv = self.round_fraction(self.max_c[(DEPENDENT - DEPENDENT) as usize]);
} else {
vv = self.max_c[(PROTO_DEPENDENT - DEPENDENT) as usize];
}
if vv != 65536 {
self.print_scaled(vv);
}
self.print_variable_name(p);
while (self.mem[(p + 1) as usize].int() % S_SCALE) > 0 {
self.print(589);
let t38 = (p + 1) as usize;
let t39 = self.mem[(p + 1) as usize].int() - 2;
self.mem[t38].set_int(t39);
}
if t == DEPENDENT {
self.print_char(61);
} else {
self.print(768);
}
self.print_dependency(s, t);
self.end_diagnostic(false);
}
}
t = (DEPENDENT + PROTO_DEPENDENT) - t;
if self.max_c[(t - DEPENDENT) as usize] > 0 {
let t40 = self.max_ptr[(t - DEPENDENT) as usize] as usize;
let t41 = self.max_link[(t - DEPENDENT) as usize];
self.mem[t40].set_rh(t41);
let t42 = (t - DEPENDENT) as usize;
let t43 = self.max_ptr[(t - DEPENDENT) as usize];
self.max_link[t42] = t43;
}
if t != DEPENDENT {
for t44 in DEPENDENT..=PROTO_DEPENDENT { t = t44;
r = self.max_link[(t - DEPENDENT) as usize];
while r != MEM_MIN {
q = self.mem[r as usize].lh();
let t50 = { let t45 = self.mem[(q + 1) as usize].rh(); let t46 = self.make_fraction(self.mem[(r + 1) as usize].int(), -v); let t47 = s; let t48 = t; let t49 = DEPENDENT; self.p_plus_fq(t45, t46, t47, t48, t49) };
let t51 = (q + 1) as usize;
self.mem[t51].set_rh(t50);
if self.mem[(q + 1) as usize].rh() == self.dep_final {
self.make_known(q, self.dep_final);
}
q = r;
r = self.mem[r as usize].rh();
self.free_node(q, DEP_NODE_SIZE);
}
}
} else {
for t52 in DEPENDENT..=PROTO_DEPENDENT { t = t52;
r = self.max_link[(t - DEPENDENT) as usize];
while r != MEM_MIN {
q = self.mem[r as usize].lh();
if t == DEPENDENT {
if self.cur_exp == q {
if self.cur_type == DEPENDENT {
self.cur_type = PROTO_DEPENDENT;
}
}
let t53 = self.p_over_v(self.mem[(q + 1) as usize].rh(), 65536, DEPENDENT, PROTO_DEPENDENT);
let t54 = (q + 1) as usize;
self.mem[t54].set_rh(t53);
self.mem[q as usize].set_b0(PROTO_DEPENDENT);
let t56 = self.round_fraction(self.mem[(r + 1) as usize].int());
let t57 = (r + 1) as usize;
self.mem[t57].set_int(t56);
}
let t63 = { let t58 = self.mem[(q + 1) as usize].rh(); let t59 = self.make_scaled(self.mem[(r + 1) as usize].int(), -v); let t60 = s; let t61 = PROTO_DEPENDENT; let t62 = PROTO_DEPENDENT; self.p_plus_fq(t58, t59, t60, t61, t62) };
let t64 = (q + 1) as usize;
self.mem[t64].set_rh(t63);
if self.mem[(q + 1) as usize].rh() == self.dep_final {
self.make_known(q, self.dep_final);
}
q = r;
r = self.mem[r as usize].rh();
self.free_node(q, DEP_NODE_SIZE);
}
}
}
self.flush_node_list(s);
if self.fix_needed {
self.fix_dependencies();
}
if self.arith_error {
self.clear_arith();
}
}
}
20 | 21 => { // token_list, structured
self.confusion(766);
}
22 | 23 => { // unsuffixed_macro, suffixed_macro
self.delete_mac_ref(self.mem[(p + 1) as usize].int());
}
_ => {
}
}
self.mem[p as usize].set_b0(UNDEFINED);
}

pub fn flush_cur_exp(&mut self, mut v: i32) {
match self.cur_type {
3 | 5 | 7 | 12 | 10 | 13 | 14 | 17 | 18 | 19 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path, transform_type, pair_type, dependent, proto_dependent, independent
self.recycle_value(self.cur_exp);
self.free_node(self.cur_exp, VALUE_NODE_SIZE);
}
6 => { // pen_type
if self.mem[self.cur_exp as usize].lh() == MEM_MIN {
self.toss_pen(self.cur_exp);
} else {
let t1 = self.cur_exp as usize;
let t2 = self.mem[self.cur_exp as usize].lh() - 1;
self.mem[t1].set_lh(t2);
}
}
4 => { // string_type
if self.str_ref[self.cur_exp as usize] < MAX_STR_REF {
if self.str_ref[self.cur_exp as usize] > 1 {
let t3 = self.cur_exp as usize;
let t4 = self.str_ref[self.cur_exp as usize] - 1;
self.str_ref[t3] = t4;
} else {
self.flush_string(self.cur_exp);
}
}
}
8 | 9 => { // future_pen, path_type
self.toss_knot_list(self.cur_exp);
}
11 => { // picture_type
self.toss_edges(self.cur_exp);
}
_ => {
}
}
self.cur_type = KNOWN;
self.cur_exp = v;
}

pub fn flush_error(&mut self, mut v: i32) {
self.error();
self.flush_cur_exp(v);
}

pub fn back_error(&mut self) {
self.ok_to_interrupt = false;
self.back_input();
self.ok_to_interrupt = true;
self.error();
}

pub fn get_x_next(&mut self) {
let mut save_exp: i32 = Default::default();
self.get_next();
if self.cur_cmd < MIN_COMMAND {
save_exp = self.stash_cur_exp();
loop {
if self.cur_cmd == DEFINED_MACRO {
self.macro_call(self.cur_mod, MEM_MIN, self.cur_sym);
} else {
self.expand();
}
self.get_next();
if self.cur_cmd >= MIN_COMMAND { break; } }
self.unstash_cur_exp(save_exp);
}
}

pub fn put_get_error(&mut self) {
self.back_error();
self.get_x_next();
}

pub fn put_get_flush_error(&mut self, mut v: i32) {
self.put_get_error();
self.flush_cur_exp(v);
}

pub fn flush_below_variable(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
if self.mem[p as usize].b0() != STRUCTURED {
self.recycle_value(p);
} else {
q = self.mem[(p + 1) as usize].rh();
while self.mem[q as usize].b1() == SUBSCR {
self.flush_below_variable(q);
r = q;
q = self.mem[q as usize].rh();
self.free_node(r, SUBSCR_NODE_SIZE);
}
r = self.mem[(p + 1) as usize].lh();
q = self.mem[r as usize].rh();
self.recycle_value(r);
if self.mem[p as usize].b1() <= SAVED_ROOT {
self.free_node(r, VALUE_NODE_SIZE);
} else {
self.free_node(r, SUBSCR_NODE_SIZE);
}
loop {
self.flush_below_variable(q);
r = q;
q = self.mem[q as usize].rh();
self.free_node(r, ATTR_NODE_SIZE);
if q == ((((MEM_MIN + 3) + 10) + 2) + 2) { break; } }
self.mem[p as usize].set_b0(UNDEFINED);
}
}

pub fn flush_variable(&mut self, mut p: i32, mut t: i32, mut discard_suffixes: bool) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut n: i32 = Default::default();
'exit_on1: {
while t != MEM_MIN {
if self.mem[p as usize].b0() != STRUCTURED {
break 'exit_on1;
}
n = self.mem[t as usize].lh();
t = self.mem[t as usize].rh();
if n == COLLECTIVE_SUBSCRIPT {
r = p + 1;
q = self.mem[r as usize].rh();
while self.mem[q as usize].b1() == SUBSCR {
self.flush_variable(q, t, discard_suffixes);
if t == MEM_MIN {
if self.mem[q as usize].b0() == STRUCTURED {
r = q;
} else {
let t2 = r as usize;
let t3 = self.mem[q as usize].rh();
self.mem[t2].set_rh(t3);
self.free_node(q, SUBSCR_NODE_SIZE);
}
} else {
r = q;
}
q = self.mem[r as usize].rh();
}
}
p = self.mem[(p + 1) as usize].lh();
loop {
r = p;
p = self.mem[p as usize].rh();
if self.mem[(p + 2) as usize].lh() >= n { break; } }
if self.mem[(p + 2) as usize].lh() != n {
break 'exit_on1;
}
}
if discard_suffixes {
self.flush_below_variable(p);
} else {
if self.mem[p as usize].b0() == STRUCTURED {
p = self.mem[(p + 1) as usize].lh();
}
self.recycle_value(p);
}
}
}

pub fn und_type(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
match self.mem[p as usize].b0() {
0 | 1 => { // undefined, vacuous
result = UNDEFINED;
}
2 | 3 => { // boolean_type, unknown_boolean
result = UNKNOWN_BOOLEAN;
}
4 | 5 => { // string_type, unknown_string
result = UNKNOWN_STRING;
}
6 | 7 | 8 => { // pen_type, unknown_pen, future_pen
result = UNKNOWN_PEN;
}
9 | 10 => { // path_type, unknown_path
result = UNKNOWN_PATH;
}
11 | 12 => { // picture_type, unknown_picture
result = UNKNOWN_PICTURE;
}
13 | 14 | 15 => { // transform_type, pair_type, numeric_type
result = self.mem[p as usize].b0();
}
16 | 17 | 18 | 19 => { // known, dependent, proto_dependent, independent
result = NUMERIC_TYPE;
}
_ => {
}
}
result }

pub fn clear_symbol(&mut self, mut p: i32, mut saving: bool) {
let mut q: i32 = Default::default();
q = self.eqtb[(p - 1) as usize].rh();
match self.eqtb[(p - 1) as usize].lh() % OUTER_TAG {
10 | 53 | 44 | 49 => { // defined_macro, secondary_primary_macro, tertiary_secondary_macro, expression_tertiary_macro
if !saving {
self.delete_mac_ref(q);
}
}
41 => { // tag_token
if q != MEM_MIN {
if saving {
self.mem[q as usize].set_b1(SAVED_ROOT);
} else {
self.flush_below_variable(q);
self.free_node(q, VALUE_NODE_SIZE);
}
}
}
_ => {
}
}
let t2 = (p - 1) as usize;
let t3 = self.eqtb[((HASH_BASE + HASH_SIZE) + 12 - 1) as usize];
self.eqtb[t2] = t3;
}

pub fn save_variable(&mut self, mut q: i32) {
let mut p: i32 = Default::default();
if self.save_ptr != MEM_MIN {
p = self.get_node(SAVE_NODE_SIZE);
self.mem[p as usize].set_lh(q);
let t2 = p as usize;
let t3 = self.save_ptr;
self.mem[t2].set_rh(t3);
let t4 = (p + 1) as usize;
let t5 = self.eqtb[(q - 1) as usize];
self.mem[t4] = t5;
self.save_ptr = p;
}
self.clear_symbol(q, self.save_ptr != MEM_MIN);
}

pub fn save_internal(&mut self, mut q: i32) {
let mut p: i32 = Default::default();
if self.save_ptr != MEM_MIN {
p = self.get_node(SAVE_NODE_SIZE);
self.mem[p as usize].set_lh(((HASH_BASE + HASH_SIZE) + 12) + q);
let t2 = p as usize;
let t3 = self.save_ptr;
self.mem[t2].set_rh(t3);
let t4 = (p + 1) as usize;
let t5 = self.internal[(q - 1) as usize];
self.mem[t4].set_int(t5);
self.save_ptr = p;
}
}

pub fn unsave(&mut self) {
let mut q: i32 = Default::default();
let mut p: i32 = Default::default();
while self.mem[self.save_ptr as usize].lh() != 0 {
q = self.mem[self.save_ptr as usize].lh();
if q > ((HASH_BASE + HASH_SIZE) + 12) {
if self.internal[(TRACING_RESTORES - 1) as usize] > 0 {
self.begin_diagnostic();
self.print_nl(516);
self.slow_print(self.int_name[(q - ((HASH_BASE + HASH_SIZE) + 12) - 1) as usize]);
self.print_char(61);
self.print_scaled(self.mem[(self.save_ptr + 1) as usize].int());
self.print_char(125);
self.end_diagnostic(false);
}
let t1 = (q - ((HASH_BASE + HASH_SIZE) + 12) - 1) as usize;
let t2 = self.mem[(self.save_ptr + 1) as usize].int();
self.internal[t1] = t2;
} else {
if self.internal[(TRACING_RESTORES - 1) as usize] > 0 {
self.begin_diagnostic();
self.print_nl(516);
self.slow_print(self.hash[(q - 1) as usize].rh());
self.print_char(125);
self.end_diagnostic(false);
}
self.clear_symbol(q, false);
let t3 = (q - 1) as usize;
let t4 = self.mem[(self.save_ptr + 1) as usize];
self.eqtb[t3] = t4;
if (self.eqtb[(q - 1) as usize].lh() % OUTER_TAG) == TAG_TOKEN {
p = self.eqtb[(q - 1) as usize].rh();
if p != MEM_MIN {
self.mem[p as usize].set_b1(ROOT);
}
}
}
p = self.mem[self.save_ptr as usize].rh();
self.free_node(self.save_ptr, SAVE_NODE_SIZE);
self.save_ptr = p;
}
p = self.mem[self.save_ptr as usize].rh();
let t6 = self.save_ptr as usize;
let t7 = self.avail;
self.mem[t6].set_rh(t7);
self.avail = self.save_ptr;
self.dyn_used = self.dyn_used - 1;
self.save_ptr = p;
}

pub fn copy_knot(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut k: i32 = Default::default();
q = self.get_node(KNOT_NODE_SIZE);
for t1 in 0..=KNOT_NODE_SIZE - 1 { k = t1;
let t2 = (q + k) as usize;
let t3 = self.mem[(p + k) as usize];
self.mem[t2] = t3;
}
result = q;
result }

pub fn copy_path(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
q = self.get_node(KNOT_NODE_SIZE);
qq = q;
pp = p;
'exit_on1: {
loop {
let t2 = qq as usize;
let t3 = self.mem[pp as usize].b0();
self.mem[t2].set_b0(t3);
let t4 = qq as usize;
let t5 = self.mem[pp as usize].b1();
self.mem[t4].set_b1(t5);
let t6 = (qq + 1) as usize;
let t7 = self.mem[(pp + 1) as usize].int();
self.mem[t6].set_int(t7);
let t8 = (qq + 2) as usize;
let t9 = self.mem[(pp + 2) as usize].int();
self.mem[t8].set_int(t9);
let t10 = (qq + 3) as usize;
let t11 = self.mem[(pp + 3) as usize].int();
self.mem[t10].set_int(t11);
let t12 = (qq + 4) as usize;
let t13 = self.mem[(pp + 4) as usize].int();
self.mem[t12].set_int(t13);
let t14 = (qq + 5) as usize;
let t15 = self.mem[(pp + 5) as usize].int();
self.mem[t14].set_int(t15);
let t16 = (qq + 6) as usize;
let t17 = self.mem[(pp + 6) as usize].int();
self.mem[t16].set_int(t17);
if self.mem[pp as usize].rh() == p {
self.mem[qq as usize].set_rh(q);
result = q;
break 'exit_on1;
}
let t19 = self.get_node(KNOT_NODE_SIZE);
let t20 = qq as usize;
self.mem[t20].set_rh(t19);
qq = self.mem[qq as usize].rh();
pp = self.mem[pp as usize].rh();
}
}
result }

pub fn htap_ypoc(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut rr: i32 = Default::default();
q = self.get_node(KNOT_NODE_SIZE);
qq = q;
pp = p;
'exit_on1: {
loop {
let t2 = qq as usize;
let t3 = self.mem[pp as usize].b0();
self.mem[t2].set_b1(t3);
let t4 = qq as usize;
let t5 = self.mem[pp as usize].b1();
self.mem[t4].set_b0(t5);
let t6 = (qq + 1) as usize;
let t7 = self.mem[(pp + 1) as usize].int();
self.mem[t6].set_int(t7);
let t8 = (qq + 2) as usize;
let t9 = self.mem[(pp + 2) as usize].int();
self.mem[t8].set_int(t9);
let t10 = (qq + 5) as usize;
let t11 = self.mem[(pp + 3) as usize].int();
self.mem[t10].set_int(t11);
let t12 = (qq + 6) as usize;
let t13 = self.mem[(pp + 4) as usize].int();
self.mem[t12].set_int(t13);
let t14 = (qq + 3) as usize;
let t15 = self.mem[(pp + 5) as usize].int();
self.mem[t14].set_int(t15);
let t16 = (qq + 4) as usize;
let t17 = self.mem[(pp + 6) as usize].int();
self.mem[t16].set_int(t17);
if self.mem[pp as usize].rh() == p {
self.mem[q as usize].set_rh(qq);
self.path_tail = pp;
result = q;
break 'exit_on1;
}
rr = self.get_node(KNOT_NODE_SIZE);
self.mem[rr as usize].set_rh(qq);
qq = rr;
pp = self.mem[pp as usize].rh();
}
}
result }

pub fn curl_ratio(&mut self, mut gamma: i32, mut a_tension: i32, mut b_tension: i32) -> i32 {
let mut result: i32 = Default::default();
let mut alpha: i32 = Default::default();
let mut beta: i32 = Default::default();
let mut num: i32 = Default::default();
let mut denom: i32 = Default::default();
let mut ff: i32 = Default::default();
alpha = self.make_fraction(65536, a_tension);
beta = self.make_fraction(65536, b_tension);
if alpha <= beta {
ff = self.make_fraction(alpha, beta);
ff = self.take_fraction(ff, ff);
gamma = self.take_fraction(gamma, ff);
beta = beta / 4096;
denom = (self.take_fraction(gamma, alpha) + 196608) - beta;
num = self.take_fraction(gamma, 805306368 - alpha) + beta;
} else {
ff = self.make_fraction(beta, alpha);
ff = self.take_fraction(ff, ff);
beta = self.take_fraction(beta, ff) / 4096;
denom = (self.take_fraction(gamma, alpha) + (ff / 1365)) - beta;
num = self.take_fraction(gamma, 805306368 - alpha) + beta;
}
if num >= (((denom + denom) + denom) + denom) {
result = 1073741824;
} else {
result = self.make_fraction(num, denom);
}
result }

pub fn set_controls(&mut self, mut p: i32, mut q: i32, mut k: i32) {
let mut rr: i32 = Default::default();
let mut ss: i32 = Default::default();
let mut lt: i32 = Default::default();
let mut rt: i32 = Default::default();
let mut sine: i32 = Default::default();
lt = self.mem[(q + 4) as usize].int().abs();
rt = self.mem[(p + 6) as usize].int().abs();
rr = self.velocity(self.st, self.ct, self.sf, self.cf, rt);
ss = self.velocity(self.sf, self.cf, self.st, self.ct, lt);
if (self.mem[(p + 6) as usize].int() < 0) || (self.mem[(q + 4) as usize].int() < 0) {
if ((self.st >= 0) && (self.sf >= 0)) || ((self.st <= 0) && (self.sf <= 0)) {
sine = self.take_fraction(self.st.abs(), self.cf) + self.take_fraction(self.sf.abs(), self.ct);
if sine > 0 {
sine = self.take_fraction(sine, 268435456 + 65536);
if self.mem[(p + 6) as usize].int() < 0 {
if self.ab_vs_cd(self.sf.abs(), 268435456, rr, sine) < 0 {
rr = self.make_fraction(self.sf.abs(), sine);
}
}
if self.mem[(q + 4) as usize].int() < 0 {
if self.ab_vs_cd(self.st.abs(), 268435456, ss, sine) < 0 {
ss = self.make_fraction(self.st.abs(), sine);
}
}
}
}
}
let t3 = self.mem[(p + 1) as usize].int() + { let t1 = self.take_fraction(self.delta_x[k as usize], self.ct) - self.take_fraction(self.delta_y[k as usize], self.st); let t2 = rr; self.take_fraction(t1, t2) };
let t4 = (p + 5) as usize;
self.mem[t4].set_int(t3);
let t7 = self.mem[(p + 2) as usize].int() + { let t5 = self.take_fraction(self.delta_y[k as usize], self.ct) + self.take_fraction(self.delta_x[k as usize], self.st); let t6 = rr; self.take_fraction(t5, t6) };
let t8 = (p + 6) as usize;
self.mem[t8].set_int(t7);
let t11 = self.mem[(q + 1) as usize].int() - { let t9 = self.take_fraction(self.delta_x[k as usize], self.cf) + self.take_fraction(self.delta_y[k as usize], self.sf); let t10 = ss; self.take_fraction(t9, t10) };
let t12 = (q + 3) as usize;
self.mem[t12].set_int(t11);
let t15 = self.mem[(q + 2) as usize].int() - { let t13 = self.take_fraction(self.delta_y[k as usize], self.cf) - self.take_fraction(self.delta_x[k as usize], self.sf); let t14 = ss; self.take_fraction(t13, t14) };
let t16 = (q + 4) as usize;
self.mem[t16].set_int(t15);
self.mem[p as usize].set_b1(EXPLICIT);
self.mem[q as usize].set_b0(EXPLICIT);
}

pub fn solve_choices(&mut self, mut p: i32, mut q: i32, mut n: i32) {
let mut k: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut aa: i32 = Default::default();
let mut bb: i32 = Default::default();
let mut cc: i32 = Default::default();
let mut ff: i32 = Default::default();
let mut acc: i32 = Default::default();
let mut dd: i32 = Default::default();
let mut ee: i32 = Default::default();
let mut lt: i32 = Default::default();
let mut rt: i32 = Default::default();
k = 0;
s = p;
'exit_on1: {
'found_on1: {
loop {
t = self.mem[s as usize].rh();
if k == 0 {
match self.mem[s as usize].b1() {
2 => { // given
if self.mem[t as usize].b0() == GIVEN {
aa = self.n_arg(self.delta_x[0], self.delta_y[0]);
self.n_sin_cos(self.mem[(p + 5) as usize].int() - aa);
self.ct = self.n_cos;
self.st = self.n_sin;
self.n_sin_cos(self.mem[(q + 3) as usize].int() - aa);
self.cf = self.n_cos;
self.sf = -self.n_sin;
self.set_controls(p, q, 0);
break 'exit_on1;
} else {
let t2 = self.mem[(s + 5) as usize].int() - self.n_arg(self.delta_x[0], self.delta_y[0]);
let t3 = 0;
self.vv[t3] = t2;
if self.vv[0].abs() > 188743680 {
if self.vv[0] > 0 {
let t4 = 0;
let t5 = self.vv[0] - 377487360;
self.vv[t4] = t5;
} else {
let t6 = 0;
let t7 = self.vv[0] + 377487360;
self.vv[t6] = t7;
}
}
self.uu[0] = 0;
self.ww[0] = 0;
}
}
3 => { // curl
if self.mem[t as usize].b0() == CURL {
self.mem[p as usize].set_b1(EXPLICIT);
self.mem[q as usize].set_b0(EXPLICIT);
lt = self.mem[(q + 4) as usize].int().abs();
rt = self.mem[(p + 6) as usize].int().abs();
if rt == 65536 {
if self.delta_x[0] >= 0 {
let t12 = (p + 5) as usize;
let t13 = self.mem[(p + 1) as usize].int() + ((self.delta_x[0] + 1) / 3);
self.mem[t12].set_int(t13);
} else {
let t14 = (p + 5) as usize;
let t15 = self.mem[(p + 1) as usize].int() + ((self.delta_x[0] - 1) / 3);
self.mem[t14].set_int(t15);
}
if self.delta_y[0] >= 0 {
let t16 = (p + 6) as usize;
let t17 = self.mem[(p + 2) as usize].int() + ((self.delta_y[0] + 1) / 3);
self.mem[t16].set_int(t17);
} else {
let t18 = (p + 6) as usize;
let t19 = self.mem[(p + 2) as usize].int() + ((self.delta_y[0] - 1) / 3);
self.mem[t18].set_int(t19);
}
} else {
ff = self.make_fraction(65536, 3 * rt);
let t20 = self.mem[(p + 1) as usize].int() + self.take_fraction(self.delta_x[0], ff);
let t21 = (p + 5) as usize;
self.mem[t21].set_int(t20);
let t22 = self.mem[(p + 2) as usize].int() + self.take_fraction(self.delta_y[0], ff);
let t23 = (p + 6) as usize;
self.mem[t23].set_int(t22);
}
if lt == 65536 {
if self.delta_x[0] >= 0 {
let t24 = (q + 3) as usize;
let t25 = self.mem[(q + 1) as usize].int() - ((self.delta_x[0] + 1) / 3);
self.mem[t24].set_int(t25);
} else {
let t26 = (q + 3) as usize;
let t27 = self.mem[(q + 1) as usize].int() - ((self.delta_x[0] - 1) / 3);
self.mem[t26].set_int(t27);
}
if self.delta_y[0] >= 0 {
let t28 = (q + 4) as usize;
let t29 = self.mem[(q + 2) as usize].int() - ((self.delta_y[0] + 1) / 3);
self.mem[t28].set_int(t29);
} else {
let t30 = (q + 4) as usize;
let t31 = self.mem[(q + 2) as usize].int() - ((self.delta_y[0] - 1) / 3);
self.mem[t30].set_int(t31);
}
} else {
ff = self.make_fraction(65536, 3 * lt);
let t32 = self.mem[(q + 1) as usize].int() - self.take_fraction(self.delta_x[0], ff);
let t33 = (q + 3) as usize;
self.mem[t33].set_int(t32);
let t34 = self.mem[(q + 2) as usize].int() - self.take_fraction(self.delta_y[0], ff);
let t35 = (q + 4) as usize;
self.mem[t35].set_int(t34);
}
break 'exit_on1;
} else {
cc = self.mem[(s + 5) as usize].int();
lt = self.mem[(t + 4) as usize].int().abs();
rt = self.mem[(s + 6) as usize].int().abs();
if (rt == 65536) && (lt == 65536) {
let t36 = self.make_fraction((cc + cc) + 65536, cc + 131072);
let t37 = 0;
self.uu[t37] = t36;
} else {
let t38 = self.curl_ratio(cc, rt, lt);
let t39 = 0;
self.uu[t39] = t38;
}
let t40 = -self.take_fraction(self.psi[0], self.uu[0]);
let t41 = 0;
self.vv[t41] = t40;
self.ww[0] = 0;
}
}
4 => { // open
self.uu[0] = 0;
self.vv[0] = 0;
self.ww[0] = 268435456;
}
_ => {
}
}
} else {
match self.mem[s as usize].b0() {
5 | 4 => { // end_cycle, open
if self.mem[(r + 6) as usize].int().abs() == 65536 {
aa = 134217728;
dd = 2 * self.delta[k as usize];
} else {
aa = self.make_fraction(65536, (3 * self.mem[(r + 6) as usize].int().abs()) - 65536);
dd = { let t46 = self.delta[k as usize]; let t47 = 805306368 - self.make_fraction(65536, self.mem[(r + 6) as usize].int().abs()); self.take_fraction(t46, t47) };
}
if self.mem[(t + 4) as usize].int().abs() == 65536 {
bb = 134217728;
ee = 2 * self.delta[(k - 1) as usize];
} else {
bb = self.make_fraction(65536, (3 * self.mem[(t + 4) as usize].int().abs()) - 65536);
ee = { let t48 = self.delta[(k - 1) as usize]; let t49 = 805306368 - self.make_fraction(65536, self.mem[(t + 4) as usize].int().abs()); self.take_fraction(t48, t49) };
}
cc = 268435456 - self.take_fraction(self.uu[(k - 1) as usize], aa);
dd = self.take_fraction(dd, cc);
lt = self.mem[(s + 4) as usize].int().abs();
rt = self.mem[(s + 6) as usize].int().abs();
if lt != rt {
if lt < rt {
ff = self.make_fraction(lt, rt);
ff = self.take_fraction(ff, ff);
dd = self.take_fraction(dd, ff);
} else {
ff = self.make_fraction(rt, lt);
ff = self.take_fraction(ff, ff);
ee = self.take_fraction(ee, ff);
}
}
ff = self.make_fraction(ee, ee + dd);
let t50 = self.take_fraction(ff, bb);
let t51 = k as usize;
self.uu[t51] = t50;
acc = -self.take_fraction(self.psi[(k + 1 - 1) as usize], self.uu[k as usize]);
if self.mem[r as usize].b1() == CURL {
self.ww[k as usize] = 0;
let t53 = acc - self.take_fraction(self.psi[0], 268435456 - ff);
let t54 = k as usize;
self.vv[t54] = t53;
} else {
ff = self.make_fraction(268435456 - ff, cc);
acc = acc - self.take_fraction(self.psi[(k - 1) as usize], ff);
ff = self.take_fraction(ff, aa);
let t55 = acc - self.take_fraction(self.vv[(k - 1) as usize], ff);
let t56 = k as usize;
self.vv[t56] = t55;
if self.ww[(k - 1) as usize] == 0 {
self.ww[k as usize] = 0;
} else {
let t58 = -self.take_fraction(self.ww[(k - 1) as usize], ff);
let t59 = k as usize;
self.ww[t59] = t58;
}
}
if self.mem[s as usize].b0() == END_CYCLE {
aa = 0;
bb = 268435456;
loop {
k = k - 1;
if k == 0 {
k = n;
}
aa = self.vv[k as usize] - self.take_fraction(aa, self.uu[k as usize]);
bb = self.ww[k as usize] - self.take_fraction(bb, self.uu[k as usize]);
if k == n { break; } }
aa = self.make_fraction(aa, 268435456 - bb);
self.theta[n as usize] = aa;
self.vv[0] = aa;
for t62 in 1..=n - 1 { k = t62;
let t63 = self.vv[k as usize] + self.take_fraction(aa, self.ww[k as usize]);
let t64 = k as usize;
self.vv[t64] = t63;
}
break 'found_on1;
}
}
3 => { // curl
cc = self.mem[(s + 3) as usize].int();
lt = self.mem[(s + 4) as usize].int().abs();
rt = self.mem[(r + 6) as usize].int().abs();
if (rt == 65536) && (lt == 65536) {
ff = self.make_fraction((cc + cc) + 65536, cc + 131072);
} else {
ff = self.curl_ratio(cc, lt, rt);
}
let t67 = -{ let t65 = self.take_fraction(self.vv[(n - 1) as usize], ff); let t66 = 268435456 - self.take_fraction(ff, self.uu[(n - 1) as usize]); self.make_fraction(t65, t66) };
let t68 = n as usize;
self.theta[t68] = t67;
break 'found_on1;
}
2 => { // given
let t69 = self.mem[(s + 3) as usize].int() - self.n_arg(self.delta_x[(n - 1) as usize], self.delta_y[(n - 1) as usize]);
let t70 = n as usize;
self.theta[t70] = t69;
if self.theta[n as usize].abs() > 188743680 {
if self.theta[n as usize] > 0 {
let t71 = n as usize;
let t72 = self.theta[n as usize] - 377487360;
self.theta[t71] = t72;
} else {
let t73 = n as usize;
let t74 = self.theta[n as usize] + 377487360;
self.theta[t73] = t74;
}
}
break 'found_on1;
}
_ => {
}
}
}
r = s;
s = t;
k = k + 1;
}
}
for t75 in (0..=n - 1).rev() { k = t75;
let t76 = self.vv[k as usize] - self.take_fraction(self.theta[(k + 1) as usize], self.uu[k as usize]);
let t77 = k as usize;
self.theta[t77] = t76;
}
s = p;
k = 0;
loop {
t = self.mem[s as usize].rh();
self.n_sin_cos(self.theta[k as usize]);
self.st = self.n_sin;
self.ct = self.n_cos;
self.n_sin_cos((-self.psi[(k + 1 - 1) as usize]) - self.theta[(k + 1) as usize]);
self.sf = self.n_sin;
self.cf = self.n_cos;
self.set_controls(s, t, k);
k = k + 1;
s = t;
if k == n { break; } }
}
}

pub fn make_choices(&mut self, mut knots: i32) {
let mut h: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut k: i32 = Default::default();
let mut n: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut delx: i32 = Default::default();
let mut dely: i32 = Default::default();
let mut sine: i32 = Default::default();
let mut cosine: i32 = Default::default();
if self.arith_error {
self.clear_arith();
}
if self.internal[(TRACING_CHOICES - 1) as usize] > 0 {
self.print_path(knots, 526, true);
}
p = knots;
loop {
q = self.mem[p as usize].rh();
if self.mem[(p + 1) as usize].int() == self.mem[(q + 1) as usize].int() {
if self.mem[(p + 2) as usize].int() == self.mem[(q + 2) as usize].int() {
if self.mem[p as usize].b1() > EXPLICIT {
self.mem[p as usize].set_b1(EXPLICIT);
if self.mem[p as usize].b0() == OPEN {
self.mem[p as usize].set_b0(CURL);
self.mem[(p + 3) as usize].set_int(65536);
}
self.mem[q as usize].set_b0(EXPLICIT);
if self.mem[q as usize].b1() == OPEN {
self.mem[q as usize].set_b1(CURL);
self.mem[(q + 5) as usize].set_int(65536);
}
let t8 = (p + 5) as usize;
let t9 = self.mem[(p + 1) as usize].int();
self.mem[t8].set_int(t9);
let t10 = (q + 3) as usize;
let t11 = self.mem[(p + 1) as usize].int();
self.mem[t10].set_int(t11);
let t12 = (p + 6) as usize;
let t13 = self.mem[(p + 2) as usize].int();
self.mem[t12].set_int(t13);
let t14 = (q + 4) as usize;
let t15 = self.mem[(p + 2) as usize].int();
self.mem[t14].set_int(t15);
}
}
}
p = q;
if p == knots { break; } }
h = knots;
'done_on1: {
loop {
if self.mem[h as usize].b0() != OPEN {
break 'done_on1;
}
if self.mem[h as usize].b1() != OPEN {
break 'done_on1;
}
h = self.mem[h as usize].rh();
if h == knots {
self.mem[h as usize].set_b0(END_CYCLE);
break 'done_on1;
}
}
}
p = h;
loop {
q = self.mem[p as usize].rh();
if self.mem[p as usize].b1() >= GIVEN {
while (self.mem[q as usize].b0() == OPEN) && (self.mem[q as usize].b1() == OPEN) {
q = self.mem[q as usize].rh();
}
k = 0;
s = p;
n = PATH_SIZE;
loop {
t = self.mem[s as usize].rh();
let t17 = k as usize;
let t18 = self.mem[(t + 1) as usize].int() - self.mem[(s + 1) as usize].int();
self.delta_x[t17] = t18;
let t19 = k as usize;
let t20 = self.mem[(t + 2) as usize].int() - self.mem[(s + 2) as usize].int();
self.delta_y[t19] = t20;
let t21 = self.pyth_add(self.delta_x[k as usize], self.delta_y[k as usize]);
let t22 = k as usize;
self.delta[t22] = t21;
if k > 0 {
sine = self.make_fraction(self.delta_y[(k - 1) as usize], self.delta[(k - 1) as usize]);
cosine = self.make_fraction(self.delta_x[(k - 1) as usize], self.delta[(k - 1) as usize]);
let t25 = { let t23 = self.take_fraction(self.delta_x[k as usize], cosine) + self.take_fraction(self.delta_y[k as usize], sine); let t24 = self.take_fraction(self.delta_y[k as usize], cosine) - self.take_fraction(self.delta_x[k as usize], sine); self.n_arg(t23, t24) };
let t26 = (k - 1) as usize;
self.psi[t26] = t25;
}
k = k + 1;
s = t;
if k == PATH_SIZE {
self.overflow(531, PATH_SIZE);
}
if s == q {
n = k;
}
if (k >= n) && (self.mem[s as usize].b0() != END_CYCLE) { break; } }
if k == n {
self.psi[(n - 1) as usize] = 0;
} else {
let t28 = (k - 1) as usize;
let t29 = self.psi[0];
self.psi[t28] = t29;
}
if self.mem[q as usize].b0() == OPEN {
delx = self.mem[(q + 5) as usize].int() - self.mem[(q + 1) as usize].int();
dely = self.mem[(q + 6) as usize].int() - self.mem[(q + 2) as usize].int();
if (delx == 0) && (dely == 0) {
self.mem[q as usize].set_b0(CURL);
self.mem[(q + 3) as usize].set_int(65536);
} else {
self.mem[q as usize].set_b0(GIVEN);
let t33 = self.n_arg(delx, dely);
let t34 = (q + 3) as usize;
self.mem[t34].set_int(t33);
}
}
if (self.mem[p as usize].b1() == OPEN) && (self.mem[p as usize].b0() == EXPLICIT) {
delx = self.mem[(p + 1) as usize].int() - self.mem[(p + 3) as usize].int();
dely = self.mem[(p + 2) as usize].int() - self.mem[(p + 4) as usize].int();
if (delx == 0) && (dely == 0) {
self.mem[p as usize].set_b1(CURL);
self.mem[(p + 5) as usize].set_int(65536);
} else {
self.mem[p as usize].set_b1(GIVEN);
let t38 = self.n_arg(delx, dely);
let t39 = (p + 5) as usize;
self.mem[t39].set_int(t38);
}
}
self.solve_choices(p, q, n);
}
p = q;
if p == h { break; } }
if self.internal[(TRACING_CHOICES - 1) as usize] > 0 {
self.print_path(knots, 527, true);
}
if self.arith_error {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(528);
self.help_ptr = 2;
self.help_line[1] = 529;
self.help_line[0] = 530;
self.put_get_error();
self.arith_error = false;
}
}

pub fn make_moves(&mut self, mut xx0: i32, mut xx1: i32, mut xx2: i32, mut xx3: i32, mut yy0: i32, mut yy1: i32, mut yy2: i32, mut yy3: i32, mut xi_corr: i32, mut eta_corr: i32) {
let mut x1: i32 = Default::default();
let mut x2: i32 = Default::default();
let mut x3: i32 = Default::default();
let mut m: i32 = Default::default();
let mut r: i32 = Default::default();
let mut y1: i32 = Default::default();
let mut y2: i32 = Default::default();
let mut y3: i32 = Default::default();
let mut n: i32 = Default::default();
let mut s: i32 = Default::default();
let mut l: i32 = Default::default();
let mut q: i32 = Default::default();
let mut t: i32 = Default::default();
let mut u: i32 = Default::default();
let mut x2a: i32 = Default::default();
let mut x3a: i32 = Default::default();
let mut y2a: i32 = Default::default();
let mut y3a: i32 = Default::default();
if (xx3 < xx0) || (yy3 < yy0) {
self.confusion(109);
}
l = 16;
self.bisect_ptr = 0;
x1 = xx1 - xx0;
x2 = xx2 - xx1;
x3 = xx3 - xx2;
if xx0 >= xi_corr {
r = (xx0 - xi_corr) % 65536;
} else {
r = (65536 - 1) - ((((-xx0) + xi_corr) - 1) % 65536);
}
m = ((xx3 - xx0) + r) / 65536;
y1 = yy1 - yy0;
y2 = yy2 - yy1;
y3 = yy3 - yy2;
if yy0 >= eta_corr {
s = (yy0 - eta_corr) % 65536;
} else {
s = (65536 - 1) - ((((-yy0) + eta_corr) - 1) % 65536);
}
n = ((yy3 - yy0) + s) / 65536;
if ((xx3 - xx0) >= 268435456) || ((yy3 - yy0) >= 268435456) {
x1 = (x1 + xi_corr) / 2;
x2 = (x2 + xi_corr) / 2;
x3 = (x3 + xi_corr) / 2;
r = (r + xi_corr) / 2;
y1 = (y1 + eta_corr) / 2;
y2 = (y2 + eta_corr) / 2;
y3 = (y3 + eta_corr) / 2;
s = (s + eta_corr) / 2;
l = 15;
}
'exit_on1: {
loop {
'continue_again2: loop {
if m == 0 {
while n > 0 {
self.move_ptr = self.move_ptr + 1;
let t3 = self.move_ptr as usize;
self.move_[t3] = 1;
n = n - 1;
}
} else {
if n == 0 {
let t4 = self.move_ptr as usize;
let t5 = self.move_[self.move_ptr as usize] + m;
self.move_[t4] = t5;
} else {
if (m + n) == 2 {
r = self.two_to_the[l as usize] - r;
s = self.two_to_the[l as usize] - s;
'done_on6: {
while l < 30 {
x3a = x3;
x2a = ((x2 + x3) + xi_corr) / 2;
x2 = ((x1 + x2) + xi_corr) / 2;
x3 = ((x2 + x2a) + xi_corr) / 2;
t = (x1 + x2) + x3;
r = (r + r) - xi_corr;
y3a = y3;
y2a = ((y2 + y3) + eta_corr) / 2;
y2 = ((y1 + y2) + eta_corr) / 2;
y3 = ((y2 + y2a) + eta_corr) / 2;
u = (y1 + y2) + y3;
s = (s + s) - eta_corr;
if t < r {
if u < s {
x1 = x3;
x2 = x2a;
x3 = x3a;
r = r - t;
y1 = y3;
y2 = y2a;
y3 = y3a;
s = s - u;
} else {
self.move_ptr = self.move_ptr + 1;
let t7 = self.move_ptr as usize;
self.move_[t7] = 2;
break 'done_on6;
}
} else {
if u < s {
let t8 = self.move_ptr as usize;
let t9 = self.move_[self.move_ptr as usize] + 1;
self.move_[t8] = t9;
self.move_ptr = self.move_ptr + 1;
let t10 = self.move_ptr as usize;
self.move_[t10] = 1;
break 'done_on6;
}
}
l = l + 1;
}
r = r - xi_corr;
s = s - eta_corr;
if (self.ab_vs_cd((x1 + x2) + x3, s, (y1 + y2) + y3, r) - xi_corr) >= 0 {
let t11 = self.move_ptr as usize;
let t12 = self.move_[self.move_ptr as usize] + 1;
self.move_[t11] = t12;
self.move_ptr = self.move_ptr + 1;
let t13 = self.move_ptr as usize;
self.move_[t13] = 1;
} else {
self.move_ptr = self.move_ptr + 1;
let t14 = self.move_ptr as usize;
self.move_[t14] = 2;
}
}
} else {
l = l + 1;
let t15 = (self.bisect_ptr + 10) as usize;
self.bisect_stack[t15] = l;
let t16 = (self.bisect_ptr + 2) as usize;
self.bisect_stack[t16] = x3;
let t17 = (self.bisect_ptr + 1) as usize;
let t18 = ((x2 + x3) + xi_corr) / 2;
self.bisect_stack[t17] = t18;
x2 = ((x1 + x2) + xi_corr) / 2;
x3 = ((x2 + self.bisect_stack[(self.bisect_ptr + 1) as usize]) + xi_corr) / 2;
let t19 = self.bisect_ptr as usize;
self.bisect_stack[t19] = x3;
r = (r + r) + xi_corr;
t = ((x1 + x2) + x3) + r;
q = t / self.two_to_the[l as usize];
let t20 = (self.bisect_ptr + 3) as usize;
let t21 = t % self.two_to_the[l as usize];
self.bisect_stack[t20] = t21;
let t22 = (self.bisect_ptr + 4) as usize;
let t23 = m - q;
self.bisect_stack[t22] = t23;
m = q;
let t24 = (self.bisect_ptr + 7) as usize;
self.bisect_stack[t24] = y3;
let t25 = (self.bisect_ptr + 6) as usize;
let t26 = ((y2 + y3) + eta_corr) / 2;
self.bisect_stack[t25] = t26;
y2 = ((y1 + y2) + eta_corr) / 2;
y3 = ((y2 + self.bisect_stack[(self.bisect_ptr + 6) as usize]) + eta_corr) / 2;
let t27 = (self.bisect_ptr + 5) as usize;
self.bisect_stack[t27] = y3;
s = (s + s) + eta_corr;
u = ((y1 + y2) + y3) + s;
q = u / self.two_to_the[l as usize];
let t28 = (self.bisect_ptr + 8) as usize;
let t29 = u % self.two_to_the[l as usize];
self.bisect_stack[t28] = t29;
let t30 = (self.bisect_ptr + 9) as usize;
let t31 = n - q;
self.bisect_stack[t30] = t31;
n = q;
self.bisect_ptr = self.bisect_ptr + MOVE_INCREMENT;
continue 'continue_again2;
}
}
}
break; }
if self.bisect_ptr == 0 {
break 'exit_on1;
}
self.bisect_ptr = self.bisect_ptr - MOVE_INCREMENT;
x1 = self.bisect_stack[self.bisect_ptr as usize];
x2 = self.bisect_stack[(self.bisect_ptr + 1) as usize];
x3 = self.bisect_stack[(self.bisect_ptr + 2) as usize];
r = self.bisect_stack[(self.bisect_ptr + 3) as usize];
m = self.bisect_stack[(self.bisect_ptr + 4) as usize];
y1 = self.bisect_stack[(self.bisect_ptr + 5) as usize];
y2 = self.bisect_stack[(self.bisect_ptr + 6) as usize];
y3 = self.bisect_stack[(self.bisect_ptr + 7) as usize];
s = self.bisect_stack[(self.bisect_ptr + 8) as usize];
n = self.bisect_stack[(self.bisect_ptr + 9) as usize];
l = self.bisect_stack[(self.bisect_ptr + 10) as usize];
}
}
}

pub fn smooth_moves(&mut self, mut b: i32, mut t: i32) {
let mut k: i32 = Default::default();
let mut a: i32 = Default::default();
let mut aa: i32 = Default::default();
let mut aaa: i32 = Default::default();
if (t - b) >= 3 {
k = b + 2;
aa = self.move_[(k - 1) as usize];
aaa = self.move_[(k - 2) as usize];
loop {
a = self.move_[k as usize];
if (a - aa).abs() > 1 {
if a > aa {
if aaa >= aa {
if a >= self.move_[(k + 1) as usize] {
let t1 = (k - 1) as usize;
let t2 = self.move_[(k - 1) as usize] + 1;
self.move_[t1] = t2;
self.move_[k as usize] = a - 1;
}
}
} else {
if aaa <= aa {
if a <= self.move_[(k + 1) as usize] {
let t4 = (k - 1) as usize;
let t5 = self.move_[(k - 1) as usize] - 1;
self.move_[t4] = t5;
self.move_[k as usize] = a + 1;
}
}
}
}
k = k + 1;
aaa = aa;
aa = a;
if k == t { break; } }
}
}

pub fn init_edges(&mut self, mut h: i32) {
self.mem[h as usize].set_lh(h);
self.mem[h as usize].set_rh(h);
self.mem[(h + 1) as usize].set_lh(ZERO_FIELD + 4095);
self.mem[(h + 1) as usize].set_rh(ZERO_FIELD - 4095);
self.mem[(h + 2) as usize].set_lh(ZERO_FIELD + 4095);
self.mem[(h + 2) as usize].set_rh(ZERO_FIELD - 4095);
self.mem[(h + 3) as usize].set_lh(ZERO_FIELD);
self.mem[(h + 3) as usize].set_rh(0);
self.mem[(h + 4) as usize].set_int(0);
self.mem[(h + 5) as usize].set_rh(h);
self.mem[(h + 5) as usize].set_lh(0);
}

pub fn fix_offset(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut delta: i32 = Default::default();
delta = 8 * (self.mem[(self.cur_edges + 3) as usize].lh() - ZERO_FIELD);
let t1 = (self.cur_edges + 3) as usize;
self.mem[t1].set_lh(ZERO_FIELD);
q = self.mem[self.cur_edges as usize].rh();
while q != self.cur_edges {
p = self.mem[(q + 1) as usize].rh();
while p != 3000000 {
let t2 = p as usize;
let t3 = self.mem[p as usize].lh() - delta;
self.mem[t2].set_lh(t3);
p = self.mem[p as usize].rh();
}
p = self.mem[(q + 1) as usize].lh();
while p > (MEM_MIN + 1) {
let t4 = p as usize;
let t5 = self.mem[p as usize].lh() - delta;
self.mem[t4].set_lh(t5);
p = self.mem[p as usize].rh();
}
q = self.mem[q as usize].rh();
}
}

pub fn edge_prep(&mut self, mut ml: i32, mut mr: i32, mut nl: i32, mut nr: i32) {
let mut delta: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
ml = ml + ZERO_FIELD;
mr = mr + ZERO_FIELD;
nl = nl + ZERO_FIELD;
nr = (nr - 1) + ZERO_FIELD;
if ml < self.mem[(self.cur_edges + 2) as usize].lh() {
let t1 = (self.cur_edges + 2) as usize;
self.mem[t1].set_lh(ml);
}
if mr > self.mem[(self.cur_edges + 2) as usize].rh() {
let t2 = (self.cur_edges + 2) as usize;
self.mem[t2].set_rh(mr);
}
if (!((((self.mem[(self.cur_edges + 2) as usize].lh() + self.mem[(self.cur_edges + 3) as usize].lh()) - ZERO_FIELD) - 4096).abs() < 4096)) || (!((((self.mem[(self.cur_edges + 2) as usize].rh() + self.mem[(self.cur_edges + 3) as usize].lh()) - ZERO_FIELD) - 4096).abs() < 4096)) {
self.fix_offset();
}
if self.mem[self.cur_edges as usize].rh() == self.cur_edges {
let t3 = (self.cur_edges + 1) as usize;
let t4 = nr + 1;
self.mem[t3].set_lh(t4);
let t5 = (self.cur_edges + 1) as usize;
self.mem[t5].set_rh(nr);
}
if nl < self.mem[(self.cur_edges + 1) as usize].lh() {
delta = self.mem[(self.cur_edges + 1) as usize].lh() - nl;
let t6 = (self.cur_edges + 1) as usize;
self.mem[t6].set_lh(nl);
p = self.mem[self.cur_edges as usize].rh();
loop {
q = self.get_node(ROW_NODE_SIZE);
self.mem[(q + 1) as usize].set_rh(3000000);
self.mem[(q + 1) as usize].set_lh(MEM_MIN + 1);
self.mem[p as usize].set_lh(q);
self.mem[q as usize].set_rh(p);
p = q;
delta = delta - 1;
if delta == 0 { break; } }
let t11 = p as usize;
let t12 = self.cur_edges;
self.mem[t11].set_lh(t12);
let t13 = self.cur_edges as usize;
self.mem[t13].set_rh(p);
if self.mem[(self.cur_edges + 5) as usize].rh() == self.cur_edges {
let t14 = (self.cur_edges + 5) as usize;
let t15 = nl - 1;
self.mem[t14].set_lh(t15);
}
}
if nr > self.mem[(self.cur_edges + 1) as usize].rh() {
delta = nr - self.mem[(self.cur_edges + 1) as usize].rh();
let t16 = (self.cur_edges + 1) as usize;
self.mem[t16].set_rh(nr);
p = self.mem[self.cur_edges as usize].lh();
loop {
q = self.get_node(ROW_NODE_SIZE);
self.mem[(q + 1) as usize].set_rh(3000000);
self.mem[(q + 1) as usize].set_lh(MEM_MIN + 1);
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(p);
p = q;
delta = delta - 1;
if delta == 0 { break; } }
let t21 = p as usize;
let t22 = self.cur_edges;
self.mem[t21].set_rh(t22);
let t23 = self.cur_edges as usize;
self.mem[t23].set_lh(p);
if self.mem[(self.cur_edges + 5) as usize].rh() == self.cur_edges {
let t24 = (self.cur_edges + 5) as usize;
let t25 = nr + 1;
self.mem[t24].set_lh(t25);
}
}
}

pub fn copy_edges(&mut self, mut h: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut r: i32 = Default::default();
let mut hh: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut rr: i32 = Default::default();
let mut ss: i32 = Default::default();
hh = self.get_node(EDGE_HEADER_SIZE);
let t1 = (hh + 1) as usize;
let t2 = self.mem[(h + 1) as usize];
self.mem[t1] = t2;
let t3 = (hh + 2) as usize;
let t4 = self.mem[(h + 2) as usize];
self.mem[t3] = t4;
let t5 = (hh + 3) as usize;
let t6 = self.mem[(h + 3) as usize];
self.mem[t5] = t6;
let t7 = (hh + 4) as usize;
let t8 = self.mem[(h + 4) as usize];
self.mem[t7] = t8;
let t9 = (hh + 5) as usize;
let t10 = self.mem[(hh + 1) as usize].rh() + 1;
self.mem[t9].set_lh(t10);
self.mem[(hh + 5) as usize].set_rh(hh);
p = self.mem[h as usize].rh();
qq = hh;
while p != h {
pp = self.get_node(ROW_NODE_SIZE);
self.mem[qq as usize].set_rh(pp);
self.mem[pp as usize].set_lh(qq);
r = self.mem[(p + 1) as usize].rh();
rr = pp + 1;
while r != 3000000 {
ss = self.get_avail();
self.mem[rr as usize].set_rh(ss);
rr = ss;
let t15 = rr as usize;
let t16 = self.mem[r as usize].lh();
self.mem[t15].set_lh(t16);
r = self.mem[r as usize].rh();
}
self.mem[rr as usize].set_rh(3000000);
r = self.mem[(p + 1) as usize].lh();
rr = 3000000 - 1;
while r > (MEM_MIN + 1) {
ss = self.get_avail();
self.mem[rr as usize].set_rh(ss);
rr = ss;
let t19 = rr as usize;
let t20 = self.mem[r as usize].lh();
self.mem[t19].set_lh(t20);
r = self.mem[r as usize].rh();
}
self.mem[rr as usize].set_rh(r);
let t22 = (pp + 1) as usize;
let t23 = self.mem[(3000000 - 1) as usize].rh();
self.mem[t22].set_lh(t23);
p = self.mem[p as usize].rh();
qq = pp;
}
self.mem[qq as usize].set_rh(hh);
self.mem[hh as usize].set_lh(qq);
result = hh;
result }

pub fn y_reflect_edges(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
p = self.mem[(self.cur_edges + 1) as usize].lh();
let t1 = (self.cur_edges + 1) as usize;
let t2 = ((ZERO_FIELD + ZERO_FIELD) - 1) - self.mem[(self.cur_edges + 1) as usize].rh();
self.mem[t1].set_lh(t2);
let t3 = (self.cur_edges + 1) as usize;
let t4 = ((ZERO_FIELD + ZERO_FIELD) - 1) - p;
self.mem[t3].set_rh(t4);
let t5 = (self.cur_edges + 5) as usize;
let t6 = ((ZERO_FIELD + ZERO_FIELD) - 1) - self.mem[(self.cur_edges + 5) as usize].lh();
self.mem[t5].set_lh(t6);
p = self.mem[self.cur_edges as usize].rh();
q = self.cur_edges;
loop {
r = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_lh(p);
q = p;
p = r;
if q == self.cur_edges { break; } }
let t9 = (self.cur_edges + 4) as usize;
self.mem[t9].set_int(0);
}

pub fn x_reflect_edges(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut m: i32 = Default::default();
p = self.mem[(self.cur_edges + 2) as usize].lh();
let t1 = (self.cur_edges + 2) as usize;
let t2 = (ZERO_FIELD + ZERO_FIELD) - self.mem[(self.cur_edges + 2) as usize].rh();
self.mem[t1].set_lh(t2);
let t3 = (self.cur_edges + 2) as usize;
let t4 = (ZERO_FIELD + ZERO_FIELD) - p;
self.mem[t3].set_rh(t4);
m = (((((ZERO_FIELD + self.mem[(self.cur_edges + 3) as usize].lh()) * 8) + ZERO_W) + 0) + ZERO_W) + 0;
let t5 = (self.cur_edges + 3) as usize;
self.mem[t5].set_lh(ZERO_FIELD);
p = self.mem[self.cur_edges as usize].rh();
loop {
q = self.mem[(p + 1) as usize].rh();
r = 3000000;
while q != 3000000 {
s = self.mem[q as usize].rh();
self.mem[q as usize].set_rh(r);
r = q;
let t7 = r as usize;
let t8 = m - self.mem[q as usize].lh();
self.mem[t7].set_lh(t8);
q = s;
}
self.mem[(p + 1) as usize].set_rh(r);
q = self.mem[(p + 1) as usize].lh();
while q > (MEM_MIN + 1) {
let t10 = q as usize;
let t11 = m - self.mem[q as usize].lh();
self.mem[t10].set_lh(t11);
q = self.mem[q as usize].rh();
}
p = self.mem[p as usize].rh();
if p == self.cur_edges { break; } }
let t12 = (self.cur_edges + 4) as usize;
self.mem[t12].set_int(0);
}

pub fn y_scale_edges(&mut self, mut s: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut r: i32 = Default::default();
let mut rr: i32 = Default::default();
let mut ss: i32 = Default::default();
let mut t: i32 = Default::default();
if ((s * ((self.mem[(self.cur_edges + 1) as usize].rh() + 1) - ZERO_FIELD)) >= 4096) || ((s * (self.mem[(self.cur_edges + 1) as usize].lh() - ZERO_FIELD)) <= (-4096)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(535);
self.help_ptr = 3;
self.help_line[2] = 536;
self.help_line[1] = 537;
self.help_line[0] = 538;
self.put_get_error();
} else {
let t4 = (self.cur_edges + 1) as usize;
let t5 = ((s * ((self.mem[(self.cur_edges + 1) as usize].rh() + 1) - ZERO_FIELD)) - 1) + ZERO_FIELD;
self.mem[t4].set_rh(t5);
let t6 = (self.cur_edges + 1) as usize;
let t7 = (s * (self.mem[(self.cur_edges + 1) as usize].lh() - ZERO_FIELD)) + ZERO_FIELD;
self.mem[t6].set_lh(t7);
p = self.cur_edges;
loop {
q = p;
p = self.mem[p as usize].rh();
for t8 in 2..=s { t = t8;
pp = self.get_node(ROW_NODE_SIZE);
self.mem[q as usize].set_rh(pp);
self.mem[p as usize].set_lh(pp);
self.mem[pp as usize].set_rh(p);
self.mem[pp as usize].set_lh(q);
q = pp;
r = self.mem[(p + 1) as usize].rh();
rr = pp + 1;
while r != 3000000 {
ss = self.get_avail();
self.mem[rr as usize].set_rh(ss);
rr = ss;
let t14 = rr as usize;
let t15 = self.mem[r as usize].lh();
self.mem[t14].set_lh(t15);
r = self.mem[r as usize].rh();
}
self.mem[rr as usize].set_rh(3000000);
r = self.mem[(p + 1) as usize].lh();
rr = 3000000 - 1;
while r > (MEM_MIN + 1) {
ss = self.get_avail();
self.mem[rr as usize].set_rh(ss);
rr = ss;
let t18 = rr as usize;
let t19 = self.mem[r as usize].lh();
self.mem[t18].set_lh(t19);
r = self.mem[r as usize].rh();
}
self.mem[rr as usize].set_rh(r);
let t21 = (pp + 1) as usize;
let t22 = self.mem[(3000000 - 1) as usize].rh();
self.mem[t21].set_lh(t22);
}
if self.mem[p as usize].rh() == self.cur_edges { break; } }
let t23 = (self.cur_edges + 4) as usize;
self.mem[t23].set_int(0);
}
}

pub fn x_scale_edges(&mut self, mut s: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut t: i32 = Default::default();
let mut w: i32 = Default::default();
let mut delta: i32 = Default::default();
if ((s * (self.mem[(self.cur_edges + 2) as usize].rh() - ZERO_FIELD)) >= 4096) || ((s * (self.mem[(self.cur_edges + 2) as usize].lh() - ZERO_FIELD)) <= (-4096)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(535);
self.help_ptr = 3;
self.help_line[2] = 539;
self.help_line[1] = 537;
self.help_line[0] = 538;
self.put_get_error();
} else {
if (self.mem[(self.cur_edges + 2) as usize].rh() != ZERO_FIELD) || (self.mem[(self.cur_edges + 2) as usize].lh() != ZERO_FIELD) {
let t4 = (self.cur_edges + 2) as usize;
let t5 = (s * (self.mem[(self.cur_edges + 2) as usize].rh() - ZERO_FIELD)) + ZERO_FIELD;
self.mem[t4].set_rh(t5);
let t6 = (self.cur_edges + 2) as usize;
let t7 = (s * (self.mem[(self.cur_edges + 2) as usize].lh() - ZERO_FIELD)) + ZERO_FIELD;
self.mem[t6].set_lh(t7);
delta = (8 * (ZERO_FIELD - (s * self.mem[(self.cur_edges + 3) as usize].lh()))) + 0;
let t8 = (self.cur_edges + 3) as usize;
self.mem[t8].set_lh(ZERO_FIELD);
q = self.mem[self.cur_edges as usize].rh();
loop {
p = self.mem[(q + 1) as usize].rh();
while p != 3000000 {
t = self.mem[p as usize].lh() - 0;
w = t % 8;
let t9 = p as usize;
let t10 = (((t - w) * s) + w) + delta;
self.mem[t9].set_lh(t10);
p = self.mem[p as usize].rh();
}
p = self.mem[(q + 1) as usize].lh();
while p > (MEM_MIN + 1) {
t = self.mem[p as usize].lh() - 0;
w = t % 8;
let t11 = p as usize;
let t12 = (((t - w) * s) + w) + delta;
self.mem[t11].set_lh(t12);
p = self.mem[p as usize].rh();
}
q = self.mem[q as usize].rh();
if q == self.cur_edges { break; } }
let t13 = (self.cur_edges + 4) as usize;
self.mem[t13].set_int(0);
}
}
}

pub fn negate_edges(&mut self, mut h: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut u: i32 = Default::default();
p = self.mem[h as usize].rh();
while p != h {
q = self.mem[(p + 1) as usize].lh();
while q > (MEM_MIN + 1) {
let t1 = q as usize;
let t2 = (8 - (2 * ((self.mem[q as usize].lh() - 0) % 8))) + self.mem[q as usize].lh();
self.mem[t1].set_lh(t2);
q = self.mem[q as usize].rh();
}
q = self.mem[(p + 1) as usize].rh();
if q != 3000000 {
loop {
let t4 = q as usize;
let t5 = (8 - (2 * ((self.mem[q as usize].lh() - 0) % 8))) + self.mem[q as usize].lh();
self.mem[t4].set_lh(t5);
q = self.mem[q as usize].rh();
if q == 3000000 { break; } }
u = p + 1;
q = self.mem[u as usize].rh();
r = q;
s = self.mem[r as usize].rh();
'done_on3: {
loop {
if self.mem[s as usize].lh() > self.mem[r as usize].lh() {
self.mem[u as usize].set_rh(q);
if s == 3000000 {
break 'done_on3;
}
u = r;
q = s;
r = q;
s = self.mem[r as usize].rh();
} else {
t = s;
s = self.mem[t as usize].rh();
self.mem[t as usize].set_rh(q);
q = t;
}
}
}
self.mem[r as usize].set_rh(3000000);
}
p = self.mem[p as usize].rh();
}
self.mem[(h + 4) as usize].set_int(0);
}

pub fn sort_edges(&mut self, mut h: i32) {
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
r = self.mem[(h + 1) as usize].lh();
self.mem[(h + 1) as usize].set_lh(MEM_MIN);
p = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(3000000);
self.mem[(3000000 - 1) as usize].set_rh(r);
while p > (MEM_MIN + 1) {
k = self.mem[p as usize].lh();
q = 3000000 - 1;
loop {
r = q;
q = self.mem[r as usize].rh();
if k <= self.mem[q as usize].lh() { break; } }
self.mem[r as usize].set_rh(p);
r = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(q);
p = r;
}
r = h + 1;
q = self.mem[r as usize].rh();
p = self.mem[(3000000 - 1) as usize].rh();
'done_on6: {
loop {
k = self.mem[p as usize].lh();
while k > self.mem[q as usize].lh() {
r = q;
q = self.mem[r as usize].rh();
}
self.mem[r as usize].set_rh(p);
s = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(q);
if s == 3000000 {
break 'done_on6;
}
r = p;
p = s;
}
}
}

pub fn cull_edges(&mut self, mut w_lo: i32, mut w_hi: i32, mut w_out: i32, mut w_in: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut w: i32 = Default::default();
let mut d: i32 = Default::default();
let mut m: i32 = Default::default();
let mut mm: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut prev_w: i32 = Default::default();
let mut n: i32 = Default::default();
let mut min_n: i32 = Default::default();
let mut max_n: i32 = Default::default();
let mut min_d: i32 = Default::default();
let mut max_d: i32 = Default::default();
min_d = 268435455;
max_d = 0;
min_n = 268435455;
max_n = 0;
p = self.mem[self.cur_edges as usize].rh();
n = self.mem[(self.cur_edges + 1) as usize].lh();
while p != self.cur_edges {
if self.mem[(p + 1) as usize].lh() > (MEM_MIN + 1) {
self.sort_edges(p);
}
if self.mem[(p + 1) as usize].rh() != 3000000 {
r = 3000000 - 1;
q = self.mem[(p + 1) as usize].rh();
ww = 0;
m = 1000000;
prev_w = 0;
'done_on1: {
loop {
if q == 3000000 {
mm = 1000000;
} else {
d = self.mem[q as usize].lh() - 0;
mm = d / 8;
ww = (ww + (d % 8)) - ZERO_W;
}
if mm > m {
if w != prev_w {
s = self.get_avail();
self.mem[r as usize].set_rh(s);
self.mem[s as usize].set_lh(((((8 * m) + 0) + ZERO_W) + w) - prev_w);
r = s;
prev_w = w;
}
if q == 3000000 {
break 'done_on1;
}
}
m = mm;
if ww >= w_lo {
if ww <= w_hi {
w = w_in;
} else {
w = w_out;
}
} else {
w = w_out;
}
s = self.mem[q as usize].rh();
let t4 = q as usize;
let t5 = self.avail;
self.mem[t4].set_rh(t5);
self.avail = q;
self.dyn_used = self.dyn_used - 1;
q = s;
}
}
self.mem[r as usize].set_rh(3000000);
let t7 = (p + 1) as usize;
let t8 = self.mem[(3000000 - 1) as usize].rh();
self.mem[t7].set_rh(t8);
if r != (3000000 - 1) {
if min_n == 268435455 {
min_n = n;
}
max_n = n;
if min_d > self.mem[self.mem[(3000000 - 1) as usize].rh() as usize].lh() {
min_d = self.mem[self.mem[(3000000 - 1) as usize].rh() as usize].lh();
}
if max_d < self.mem[r as usize].lh() {
max_d = self.mem[r as usize].lh();
}
}
}
p = self.mem[p as usize].rh();
n = n + 1;
}
if min_n > max_n {
p = self.mem[self.cur_edges as usize].rh();
while p != self.cur_edges {
q = self.mem[p as usize].rh();
self.free_node(p, ROW_NODE_SIZE);
p = q;
}
self.init_edges(self.cur_edges);
} else {
n = self.mem[(self.cur_edges + 1) as usize].lh();
let t9 = (self.cur_edges + 1) as usize;
self.mem[t9].set_lh(min_n);
while min_n > n {
p = self.mem[self.cur_edges as usize].rh();
let t10 = self.cur_edges as usize;
let t11 = self.mem[p as usize].rh();
self.mem[t10].set_rh(t11);
let t12 = self.mem[p as usize].rh() as usize;
let t13 = self.cur_edges;
self.mem[t12].set_lh(t13);
self.free_node(p, ROW_NODE_SIZE);
n = n + 1;
}
n = self.mem[(self.cur_edges + 1) as usize].rh();
let t14 = (self.cur_edges + 1) as usize;
self.mem[t14].set_rh(max_n);
let t15 = (self.cur_edges + 5) as usize;
let t16 = max_n + 1;
self.mem[t15].set_lh(t16);
let t17 = (self.cur_edges + 5) as usize;
let t18 = self.cur_edges;
self.mem[t17].set_rh(t18);
while max_n < n {
p = self.mem[self.cur_edges as usize].lh();
let t19 = self.cur_edges as usize;
let t20 = self.mem[p as usize].lh();
self.mem[t19].set_lh(t20);
let t21 = self.mem[p as usize].lh() as usize;
let t22 = self.cur_edges;
self.mem[t21].set_rh(t22);
self.free_node(p, ROW_NODE_SIZE);
n = n - 1;
}
let t23 = (self.cur_edges + 2) as usize;
let t24 = (((min_d - 0) / 8) - self.mem[(self.cur_edges + 3) as usize].lh()) + ZERO_FIELD;
self.mem[t23].set_lh(t24);
let t25 = (self.cur_edges + 2) as usize;
let t26 = (((max_d - 0) / 8) - self.mem[(self.cur_edges + 3) as usize].lh()) + ZERO_FIELD;
self.mem[t25].set_rh(t26);
}
let t27 = (self.cur_edges + 4) as usize;
self.mem[t27].set_int(0);
}

pub fn xy_swap_edges(&mut self) {
let mut m_magic: i32 = Default::default();
let mut n_magic: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut m_spread: i32 = Default::default();
let mut j: i32 = Default::default();
let mut jj: i32 = Default::default();
let mut m: i32 = Default::default();
let mut mm: i32 = Default::default();
let mut pd: i32 = Default::default();
let mut rd: i32 = Default::default();
let mut pm: i32 = Default::default();
let mut rm: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut dw: i32 = Default::default();
let mut extras: i32 = Default::default();
let mut xw: i32 = Default::default();
let mut k: i32 = Default::default();
m_spread = self.mem[(self.cur_edges + 2) as usize].rh() - self.mem[(self.cur_edges + 2) as usize].lh();
if m_spread > MOVE_SIZE {
self.overflow(540, MOVE_SIZE);
}
for t1 in 0..=m_spread { j = t1;
self.move_[j as usize] = 3000000;
}
p = self.get_node(ROW_NODE_SIZE);
self.mem[(p + 1) as usize].set_rh(3000000);
self.mem[(p + 1) as usize].set_lh(MEM_MIN);
let t5 = p as usize;
let t6 = self.cur_edges;
self.mem[t5].set_lh(t6);
let t7 = self.mem[self.cur_edges as usize].rh() as usize;
self.mem[t7].set_lh(p);
p = self.get_node(ROW_NODE_SIZE);
self.mem[(p + 1) as usize].set_rh(3000000);
let t9 = p as usize;
let t10 = self.mem[self.cur_edges as usize].lh();
self.mem[t9].set_lh(t10);
m_magic = (self.mem[(self.cur_edges + 2) as usize].lh() + self.mem[(self.cur_edges + 3) as usize].lh()) - ZERO_FIELD;
n_magic = (((8 * self.mem[(self.cur_edges + 1) as usize].rh()) + 8) + ZERO_W) + 0;
loop {
q = self.mem[p as usize].lh();
if self.mem[(q + 1) as usize].lh() > (MEM_MIN + 1) {
self.sort_edges(q);
}
r = self.mem[(p + 1) as usize].rh();
self.free_node(p, ROW_NODE_SIZE);
p = r;
pd = self.mem[p as usize].lh() - 0;
pm = pd / 8;
r = self.mem[(q + 1) as usize].rh();
rd = self.mem[r as usize].lh() - 0;
rm = rd / 8;
w = 0;
'done_on11: {
loop {
if pm < rm {
mm = pm;
} else {
mm = rm;
}
if w != 0 {
if m != mm {
if (mm - m_magic) >= MOVE_SIZE {
self.confusion(510);
}
extras = (w.abs() - 1) / 3;
if extras > 0 {
if w > 0 {
xw = 3;
} else {
xw = -3;
}
ww = w - (extras * xw);
} else {
ww = w;
}
loop {
j = m - m_magic;
for t12 in 1..=extras { k = t12;
s = self.get_avail();
self.mem[s as usize].set_lh(n_magic + xw);
let t14 = s as usize;
let t15 = self.move_[j as usize];
self.mem[t14].set_rh(t15);
self.move_[j as usize] = s;
}
s = self.get_avail();
let t17 = s as usize;
let t18 = n_magic + ww;
self.mem[t17].set_lh(t18);
let t19 = s as usize;
let t20 = self.move_[j as usize];
self.mem[t19].set_rh(t20);
self.move_[j as usize] = s;
m = m + 1;
if m == mm { break; } }
}
}
if pd < rd {
dw = (pd % 8) - ZERO_W;
s = self.mem[p as usize].rh();
let t22 = p as usize;
let t23 = self.avail;
self.mem[t22].set_rh(t23);
self.avail = p;
self.dyn_used = self.dyn_used - 1;
p = s;
pd = self.mem[p as usize].lh() - 0;
pm = pd / 8;
} else {
if r == 3000000 {
break 'done_on11;
}
dw = -((rd % 8) - ZERO_W);
r = self.mem[r as usize].rh();
rd = self.mem[r as usize].lh() - 0;
rm = rd / 8;
}
m = mm;
w = w + dw;
}
}
p = q;
n_magic = n_magic - 8;
if self.mem[p as usize].lh() == self.cur_edges { break; } }
self.free_node(p, ROW_NODE_SIZE);
self.move_[m_spread as usize] = 0;
j = 0;
while self.move_[j as usize] == 3000000 {
j = j + 1;
}
if j == m_spread {
self.init_edges(self.cur_edges);
} else {
mm = self.mem[(self.cur_edges + 2) as usize].lh();
let t25 = (self.cur_edges + 2) as usize;
let t26 = self.mem[(self.cur_edges + 1) as usize].lh();
self.mem[t25].set_lh(t26);
let t27 = (self.cur_edges + 2) as usize;
let t28 = self.mem[(self.cur_edges + 1) as usize].rh() + 1;
self.mem[t27].set_rh(t28);
let t29 = (self.cur_edges + 3) as usize;
self.mem[t29].set_lh(ZERO_FIELD);
jj = m_spread - 1;
while self.move_[jj as usize] == 3000000 {
jj = jj - 1;
}
let t30 = (self.cur_edges + 1) as usize;
let t31 = j + mm;
self.mem[t30].set_lh(t31);
let t32 = (self.cur_edges + 1) as usize;
let t33 = jj + mm;
self.mem[t32].set_rh(t33);
q = self.cur_edges;
loop {
p = self.get_node(ROW_NODE_SIZE);
self.mem[q as usize].set_rh(p);
self.mem[p as usize].set_lh(q);
let t36 = (p + 1) as usize;
let t37 = self.move_[j as usize];
self.mem[t36].set_rh(t37);
self.mem[(p + 1) as usize].set_lh(MEM_MIN);
j = j + 1;
q = p;
if j > jj { break; } }
let t39 = q as usize;
let t40 = self.cur_edges;
self.mem[t39].set_rh(t40);
let t41 = self.cur_edges as usize;
self.mem[t41].set_lh(q);
let t42 = (self.cur_edges + 5) as usize;
let t43 = self.mem[(self.cur_edges + 1) as usize].rh() + 1;
self.mem[t42].set_lh(t43);
let t44 = (self.cur_edges + 5) as usize;
let t45 = self.cur_edges;
self.mem[t44].set_rh(t45);
let t46 = (self.cur_edges + 4) as usize;
self.mem[t46].set_int(0);
}
}

pub fn merge_edges(&mut self, mut h: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut rr: i32 = Default::default();
let mut n: i32 = Default::default();
let mut k: i32 = Default::default();
let mut delta: i32 = Default::default();
if self.mem[h as usize].rh() != h {
if (((self.mem[(h + 2) as usize].lh() < self.mem[(self.cur_edges + 2) as usize].lh()) || (self.mem[(h + 2) as usize].rh() > self.mem[(self.cur_edges + 2) as usize].rh())) || (self.mem[(h + 1) as usize].lh() < self.mem[(self.cur_edges + 1) as usize].lh())) || (self.mem[(h + 1) as usize].rh() > self.mem[(self.cur_edges + 1) as usize].rh()) {
self.edge_prep(self.mem[(h + 2) as usize].lh() - ZERO_FIELD, self.mem[(h + 2) as usize].rh() - ZERO_FIELD, self.mem[(h + 1) as usize].lh() - ZERO_FIELD, (self.mem[(h + 1) as usize].rh() - ZERO_FIELD) + 1);
}
if self.mem[(h + 3) as usize].lh() != self.mem[(self.cur_edges + 3) as usize].lh() {
pp = self.mem[h as usize].rh();
delta = 8 * (self.mem[(self.cur_edges + 3) as usize].lh() - self.mem[(h + 3) as usize].lh());
loop {
qq = self.mem[(pp + 1) as usize].rh();
while qq != 3000000 {
let t1 = qq as usize;
let t2 = self.mem[qq as usize].lh() + delta;
self.mem[t1].set_lh(t2);
qq = self.mem[qq as usize].rh();
}
qq = self.mem[(pp + 1) as usize].lh();
while qq > (MEM_MIN + 1) {
let t3 = qq as usize;
let t4 = self.mem[qq as usize].lh() + delta;
self.mem[t3].set_lh(t4);
qq = self.mem[qq as usize].rh();
}
pp = self.mem[pp as usize].rh();
if pp == h { break; } }
}
n = self.mem[(self.cur_edges + 1) as usize].lh();
p = self.mem[self.cur_edges as usize].rh();
pp = self.mem[h as usize].rh();
while n < self.mem[(h + 1) as usize].lh() {
n = n + 1;
p = self.mem[p as usize].rh();
}
loop {
qq = self.mem[(pp + 1) as usize].lh();
if qq > (MEM_MIN + 1) {
if self.mem[(p + 1) as usize].lh() <= (MEM_MIN + 1) {
self.mem[(p + 1) as usize].set_lh(qq);
} else {
while self.mem[qq as usize].rh() > (MEM_MIN + 1) {
qq = self.mem[qq as usize].rh();
}
let t7 = qq as usize;
let t8 = self.mem[(p + 1) as usize].lh();
self.mem[t7].set_rh(t8);
let t9 = (p + 1) as usize;
let t10 = self.mem[(pp + 1) as usize].lh();
self.mem[t9].set_lh(t10);
}
}
self.mem[(pp + 1) as usize].set_lh(MEM_MIN);
qq = self.mem[(pp + 1) as usize].rh();
'done_on5: {
if qq != 3000000 {
if self.mem[(p + 1) as usize].lh() == (MEM_MIN + 1) {
self.mem[(p + 1) as usize].set_lh(MEM_MIN);
}
self.mem[(pp + 1) as usize].set_rh(3000000);
r = p + 1;
q = self.mem[r as usize].rh();
if q == 3000000 {
self.mem[(p + 1) as usize].set_rh(qq);
} else {
loop {
k = self.mem[qq as usize].lh();
while k > self.mem[q as usize].lh() {
r = q;
q = self.mem[r as usize].rh();
}
self.mem[r as usize].set_rh(qq);
rr = self.mem[qq as usize].rh();
self.mem[qq as usize].set_rh(q);
if rr == 3000000 {
break 'done_on5;
}
r = qq;
qq = rr;
}
}
}
}
pp = self.mem[pp as usize].rh();
p = self.mem[p as usize].rh();
if pp == h { break; } }
}
}

pub fn total_weight(&mut self, mut h: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut n: i32 = Default::default();
let mut m: i32 = Default::default();
n = 0;
p = self.mem[h as usize].rh();
while p != h {
q = self.mem[(p + 1) as usize].rh();
while q != 3000000 {
m = self.mem[q as usize].lh() - 0;
n = n - (((m % 8) - ZERO_W) * (m / 8));
q = self.mem[q as usize].rh();
}
q = self.mem[(p + 1) as usize].lh();
while q > (MEM_MIN + 1) {
m = self.mem[q as usize].lh() - 0;
n = n - (((m % 8) - ZERO_W) * (m / 8));
q = self.mem[q as usize].rh();
}
p = self.mem[p as usize].rh();
}
result = n;
result }

pub fn begin_edge_tracing(&mut self) {
self.print_diagnostic(541, 285, true);
self.print(542);
self.print_int(self.cur_wt);
self.print_char(41);
self.trace_x = -4096;
}

pub fn trace_a_corner(&mut self) {
if self.file_offset > (MAX_PRINT_LINE - 13) {
self.print_nl(285);
}
self.print_char(40);
self.print_int(self.trace_x);
self.print_char(44);
self.print_int(self.trace_yy);
self.print_char(41);
self.trace_y = self.trace_yy;
}

pub fn end_edge_tracing(&mut self) {
if self.trace_x == (-4096) {
self.print_nl(543);
} else {
self.trace_a_corner();
self.print_char(46);
}
self.end_diagnostic(true);
}

pub fn trace_new_edge(&mut self, mut r: i32, mut n: i32) {
let mut d: i32 = Default::default();
let mut w: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n0: i32 = Default::default();
let mut n1: i32 = Default::default();
d = self.mem[r as usize].lh() - 0;
w = (d % 8) - ZERO_W;
m = (d / 8) - self.mem[(self.cur_edges + 3) as usize].lh();
if w == self.cur_wt {
n0 = n + 1;
n1 = n;
} else {
n0 = n;
n1 = n + 1;
}
if m != self.trace_x {
if self.trace_x == (-4096) {
self.print_nl(285);
self.trace_yy = n0;
} else {
if self.trace_yy != n0 {
self.print_char(63);
} else {
self.trace_a_corner();
}
}
self.trace_x = m;
self.trace_a_corner();
} else {
if n0 != self.trace_yy {
self.print_char(33);
}
if ((n0 < n1) && (self.trace_y > self.trace_yy)) || ((n0 > n1) && (self.trace_y < self.trace_yy)) {
self.trace_a_corner();
}
}
self.trace_yy = n1;
}

pub fn line_edges(&mut self, mut x0: i32, mut y0: i32, mut x1: i32, mut y1: i32) {
let mut m0: i32 = Default::default();
let mut n0: i32 = Default::default();
let mut m1: i32 = Default::default();
let mut n1: i32 = Default::default();
let mut delx: i32 = Default::default();
let mut dely: i32 = Default::default();
let mut yt: i32 = Default::default();
let mut tx: i32 = Default::default();
let mut p: i32 = Default::default();
let mut r: i32 = Default::default();
let mut base: i32 = Default::default();
let mut n: i32 = Default::default();
n0 = self.round_unscaled(y0);
n1 = self.round_unscaled(y1);
if n0 != n1 {
m0 = self.round_unscaled(x0);
m1 = self.round_unscaled(x1);
delx = x1 - x0;
dely = y1 - y0;
yt = (n0 * 65536) - 32768;
y0 = y0 - yt;
y1 = y1 - yt;
if n0 < n1 {
base = (((8 * self.mem[(self.cur_edges + 3) as usize].lh()) + 0) + ZERO_W) - self.cur_wt;
if m0 <= m1 {
self.edge_prep(m0, m1, n0, n1);
} else {
self.edge_prep(m1, m0, n0, n1);
}
n = self.mem[(self.cur_edges + 5) as usize].lh() - ZERO_FIELD;
p = self.mem[(self.cur_edges + 5) as usize].rh();
if n != n0 {
if n < n0 {
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if n == n0 { break; } }
} else {
loop {
n = n - 1;
p = self.mem[p as usize].lh();
if n == n0 { break; } }
}
}
y0 = 65536 - y0;
'done_on1: {
loop {
r = self.get_avail();
let t2 = r as usize;
let t3 = self.mem[(p + 1) as usize].lh();
self.mem[t2].set_rh(t3);
self.mem[(p + 1) as usize].set_lh(r);
tx = { let t5 = delx; let t6 = self.make_fraction(y0, dely); self.take_fraction(t5, t6) };
if self.ab_vs_cd(delx, y0, dely, tx) < 0 {
tx = tx - 1;
}
let t7 = (8 * self.round_unscaled(x0 + tx)) + base;
let t8 = r as usize;
self.mem[t8].set_lh(t7);
y1 = y1 - 65536;
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.trace_new_edge(r, n);
}
if y1 < 65536 {
break 'done_on1;
}
p = self.mem[p as usize].rh();
y0 = y0 + 65536;
n = n + 1;
}
}
} else {
base = (((8 * self.mem[(self.cur_edges + 3) as usize].lh()) + 0) + ZERO_W) + self.cur_wt;
if m0 <= m1 {
self.edge_prep(m0, m1, n1, n0);
} else {
self.edge_prep(m1, m0, n1, n0);
}
n0 = n0 - 1;
n = self.mem[(self.cur_edges + 5) as usize].lh() - ZERO_FIELD;
p = self.mem[(self.cur_edges + 5) as usize].rh();
if n != n0 {
if n < n0 {
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if n == n0 { break; } }
} else {
loop {
n = n - 1;
p = self.mem[p as usize].lh();
if n == n0 { break; } }
}
}
'done1_on9: {
loop {
r = self.get_avail();
let t10 = r as usize;
let t11 = self.mem[(p + 1) as usize].lh();
self.mem[t10].set_rh(t11);
self.mem[(p + 1) as usize].set_lh(r);
tx = { let t13 = delx; let t14 = self.make_fraction(y0, dely); self.take_fraction(t13, t14) };
if self.ab_vs_cd(delx, y0, dely, tx) < 0 {
tx = tx + 1;
}
let t15 = (8 * self.round_unscaled(x0 - tx)) + base;
let t16 = r as usize;
self.mem[t16].set_lh(t15);
y1 = y1 + 65536;
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.trace_new_edge(r, n);
}
if y1 >= 0 {
break 'done1_on9;
}
p = self.mem[p as usize].lh();
y0 = y0 + 65536;
n = n - 1;
}
}
}
let t17 = (self.cur_edges + 5) as usize;
self.mem[t17].set_rh(p);
let t18 = (self.cur_edges + 5) as usize;
let t19 = n + ZERO_FIELD;
self.mem[t18].set_lh(t19);
}
}

pub fn move_to_edges(&mut self, mut m0: i32, mut n0: i32, mut m1: i32, mut n1: i32) {
let mut delta: i32 = Default::default();
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut r: i32 = Default::default();
let mut dx: i32 = Default::default();
let mut edge_and_weight: i32 = Default::default();
let mut j: i32 = Default::default();
let mut n: i32 = Default::default();
delta = n1 - n0;
'done_on1: {
'slow_case_down_on1: {
'slow_case_up_on1: {
'fast_case_down_on1: {
'fast_case_up_on1: {
match self.octant {
1 => { // first_octant
dx = 8;
self.edge_prep(m0, m1, n0, n1);
break 'fast_case_up_on1;
}
5 => { // second_octant
dx = 8;
self.edge_prep(n0, n1, m0, m1);
break 'slow_case_up_on1;
}
6 => { // third_octant
dx = -8;
self.edge_prep(-n1, -n0, m0, m1);
n0 = -n0;
break 'slow_case_up_on1;
}
2 => { // fourth_octant
dx = -8;
self.edge_prep(-m1, -m0, n0, n1);
m0 = -m0;
break 'fast_case_up_on1;
}
4 => { // fifth_octant
dx = -8;
self.edge_prep(-m1, -m0, -n1, -n0);
m0 = -m0;
break 'fast_case_down_on1;
}
8 => { // sixth_octant
dx = -8;
self.edge_prep(-n1, -n0, -m1, -m0);
n0 = -n0;
break 'slow_case_down_on1;
}
7 => { // seventh_octant
dx = 8;
self.edge_prep(n0, n1, -m1, -m0);
break 'slow_case_down_on1;
}
3 => { // eighth_octant
dx = 8;
self.edge_prep(m0, m1, -n1, -n0);
break 'fast_case_down_on1;
}
_ => {
}
}
}
n = self.mem[(self.cur_edges + 5) as usize].lh() - ZERO_FIELD;
p = self.mem[(self.cur_edges + 5) as usize].rh();
if n != n0 {
if n < n0 {
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if n == n0 { break; } }
} else {
loop {
n = n - 1;
p = self.mem[p as usize].lh();
if n == n0 { break; } }
}
}
if delta > 0 {
k = 0;
edge_and_weight = (((8 * (m0 + self.mem[(self.cur_edges + 3) as usize].lh())) + 0) + ZERO_W) - self.cur_wt;
loop {
edge_and_weight = edge_and_weight + (dx * self.move_[k as usize]);
r = self.avail;
if r == MEM_MIN {
r = self.get_avail();
} else {
self.avail = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
}
let t3 = r as usize;
let t4 = self.mem[(p + 1) as usize].lh();
self.mem[t3].set_rh(t4);
self.mem[r as usize].set_lh(edge_and_weight);
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.trace_new_edge(r, n);
}
self.mem[(p + 1) as usize].set_lh(r);
p = self.mem[p as usize].rh();
k = k + 1;
n = n + 1;
if k == delta { break; } }
}
break 'done_on1;
}
n0 = (-n0) - 1;
n = self.mem[(self.cur_edges + 5) as usize].lh() - ZERO_FIELD;
p = self.mem[(self.cur_edges + 5) as usize].rh();
if n != n0 {
if n < n0 {
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if n == n0 { break; } }
} else {
loop {
n = n - 1;
p = self.mem[p as usize].lh();
if n == n0 { break; } }
}
}
if delta > 0 {
k = 0;
edge_and_weight = (((8 * (m0 + self.mem[(self.cur_edges + 3) as usize].lh())) + 0) + ZERO_W) + self.cur_wt;
loop {
edge_and_weight = edge_and_weight + (dx * self.move_[k as usize]);
r = self.avail;
if r == MEM_MIN {
r = self.get_avail();
} else {
self.avail = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
}
let t8 = r as usize;
let t9 = self.mem[(p + 1) as usize].lh();
self.mem[t8].set_rh(t9);
self.mem[r as usize].set_lh(edge_and_weight);
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.trace_new_edge(r, n);
}
self.mem[(p + 1) as usize].set_lh(r);
p = self.mem[p as usize].lh();
k = k + 1;
n = n - 1;
if k == delta { break; } }
}
break 'done_on1;
}
edge_and_weight = (((8 * (n0 + self.mem[(self.cur_edges + 3) as usize].lh())) + 0) + ZERO_W) - self.cur_wt;
n0 = m0;
k = 0;
n = self.mem[(self.cur_edges + 5) as usize].lh() - ZERO_FIELD;
p = self.mem[(self.cur_edges + 5) as usize].rh();
if n != n0 {
if n < n0 {
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if n == n0 { break; } }
} else {
loop {
n = n - 1;
p = self.mem[p as usize].lh();
if n == n0 { break; } }
}
}
loop {
j = self.move_[k as usize];
while j > 0 {
r = self.avail;
if r == MEM_MIN {
r = self.get_avail();
} else {
self.avail = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
}
let t13 = r as usize;
let t14 = self.mem[(p + 1) as usize].lh();
self.mem[t13].set_rh(t14);
self.mem[r as usize].set_lh(edge_and_weight);
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.trace_new_edge(r, n);
}
self.mem[(p + 1) as usize].set_lh(r);
p = self.mem[p as usize].rh();
j = j - 1;
n = n + 1;
}
edge_and_weight = edge_and_weight + dx;
k = k + 1;
if k > delta { break; } }
break 'done_on1;
}
edge_and_weight = (((8 * (n0 + self.mem[(self.cur_edges + 3) as usize].lh())) + 0) + ZERO_W) + self.cur_wt;
n0 = (-m0) - 1;
k = 0;
n = self.mem[(self.cur_edges + 5) as usize].lh() - ZERO_FIELD;
p = self.mem[(self.cur_edges + 5) as usize].rh();
if n != n0 {
if n < n0 {
loop {
n = n + 1;
p = self.mem[p as usize].rh();
if n == n0 { break; } }
} else {
loop {
n = n - 1;
p = self.mem[p as usize].lh();
if n == n0 { break; } }
}
}
loop {
j = self.move_[k as usize];
while j > 0 {
r = self.avail;
if r == MEM_MIN {
r = self.get_avail();
} else {
self.avail = self.mem[r as usize].rh();
self.mem[r as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
}
let t18 = r as usize;
let t19 = self.mem[(p + 1) as usize].lh();
self.mem[t18].set_rh(t19);
self.mem[r as usize].set_lh(edge_and_weight);
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.trace_new_edge(r, n);
}
self.mem[(p + 1) as usize].set_lh(r);
p = self.mem[p as usize].lh();
j = j - 1;
n = n - 1;
}
edge_and_weight = edge_and_weight + dx;
k = k + 1;
if k > delta { break; } }
break 'done_on1;
}
let t22 = (self.cur_edges + 5) as usize;
let t23 = n + ZERO_FIELD;
self.mem[t22].set_lh(t23);
let t24 = (self.cur_edges + 5) as usize;
self.mem[t24].set_rh(p);
}

pub fn skew(&mut self, mut x: i32, mut y: i32, mut octant: i32) {
match octant {
1 => { // first_octant
self.cur_x = x - y;
self.cur_y = y;
}
5 => { // second_octant
self.cur_x = y - x;
self.cur_y = x;
}
6 => { // third_octant
self.cur_x = y + x;
self.cur_y = -x;
}
2 => { // fourth_octant
self.cur_x = (-x) - y;
self.cur_y = y;
}
4 => { // fifth_octant
self.cur_x = (-x) + y;
self.cur_y = -y;
}
8 => { // sixth_octant
self.cur_x = (-y) + x;
self.cur_y = -x;
}
7 => { // seventh_octant
self.cur_x = (-y) - x;
self.cur_y = x;
}
3 => { // eighth_octant
self.cur_x = x + y;
self.cur_y = -y;
}
_ => {
}
}
}

pub fn abnegate(&mut self, mut x: i32, mut y: i32, mut octant_before: i32, mut octant_after: i32) {
if (octant_before & 1 != 0) == (octant_after & 1 != 0) {
self.cur_x = x;
} else {
self.cur_x = -x;
}
if (octant_before > NEGATE_Y) == (octant_after > NEGATE_Y) {
self.cur_y = y;
} else {
self.cur_y = -y;
}
}

pub fn crossing_point(&mut self, mut a: i32, mut b: i32, mut c: i32) -> i32 {
let mut result: i32 = Default::default();
let mut d: i32 = Default::default();
let mut x: i32 = Default::default();
let mut xx: i32 = Default::default();
let mut x0: i32 = Default::default();
let mut x1: i32 = Default::default();
let mut x2: i32 = Default::default();
'exit_on1: {
if a < 0 {
result = 0;
break 'exit_on1;
}
if c >= 0 {
if b >= 0 {
if c > 0 {
result = 268435456 + 1;
break 'exit_on1;
} else {
if (a == 0) && (b == 0) {
result = 268435456 + 1;
break 'exit_on1;
} else {
result = 268435456;
break 'exit_on1;
}
}
}
if a == 0 {
result = 0;
break 'exit_on1;
}
} else {
if a == 0 {
if b <= 0 {
result = 0;
break 'exit_on1;
}
}
}
d = 1;
x0 = a;
x1 = a - b;
x2 = b - c;
loop {
x = (x1 + x2) / 2;
if (x1 - x0) > x0 {
x2 = x;
x0 = x0 + x0;
d = d + d;
} else {
xx = (x1 + x) - x0;
if xx > x0 {
x2 = x;
x0 = x0 + x0;
d = d + d;
} else {
x0 = x0 - xx;
if x <= x0 {
if (x + x2) <= x0 {
result = 268435456 + 1;
break 'exit_on1;
}
}
x1 = x;
d = (d + d) + 1;
}
}
if d >= 268435456 { break; } }
result = d - 268435456;
}
result }

pub fn print_spec(&mut self, mut s: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut octant: i32 = Default::default();
self.print_diagnostic(544, s, true);
p = self.cur_spec;
octant = self.mem[(p + 3) as usize].int();
self.print_ln();
self.unskew(self.mem[(self.cur_spec + 1) as usize].int(), self.mem[(self.cur_spec + 2) as usize].int(), octant);
self.print_two(self.cur_x, self.cur_y);
self.print(545);
'done_on1: {
loop {
self.print(self.octant_dir[(octant - FIRST_OCTANT) as usize]);
self.print_char(39);
'not_found_on2: {
loop {
q = self.mem[p as usize].rh();
if self.mem[p as usize].b1() == ENDPOINT {
break 'not_found_on2;
}
self.print_nl(556);
self.unskew(self.mem[(p + 5) as usize].int(), self.mem[(p + 6) as usize].int(), octant);
self.print_two(self.cur_x, self.cur_y);
self.print(523);
self.unskew(self.mem[(q + 3) as usize].int(), self.mem[(q + 4) as usize].int(), octant);
self.print_two(self.cur_x, self.cur_y);
self.print_nl(520);
self.unskew(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int(), octant);
self.print_two(self.cur_x, self.cur_y);
self.print(557);
self.print_int(self.mem[q as usize].b0() - 1);
p = q;
}
}
if q == self.cur_spec {
break 'done_on1;
}
p = q;
octant = self.mem[(p + 3) as usize].int();
self.print_nl(546);
}
}
self.print_nl(547);
self.end_diagnostic(true);
}

pub fn print_strange(&mut self, mut s: i32) {
let mut p: i32 = Default::default();
let mut f: i32 = Default::default();
let mut q: i32 = Default::default();
let mut t: i32 = Default::default();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(62);
p = self.cur_spec;
t = MAX_QUARTERWORD + 1;
loop {
p = self.mem[p as usize].rh();
if self.mem[p as usize].b0() != ENDPOINT {
if self.mem[p as usize].b0() < t {
f = p;
}
t = self.mem[p as usize].b0();
}
if p == self.cur_spec { break; } }
p = self.cur_spec;
q = p;
loop {
p = self.mem[p as usize].rh();
if self.mem[p as usize].b0() == ENDPOINT {
q = p;
}
if p == f { break; } }
t = 0;
loop {
if self.mem[p as usize].b0() != ENDPOINT {
if self.mem[p as usize].b0() != t {
t = self.mem[p as usize].b0();
self.print_char(32);
self.print_int(t - 1);
}
if q != MEM_MIN {
if self.mem[self.mem[q as usize].rh() as usize].b0() == ENDPOINT {
self.print(558);
self.print(self.octant_dir[(self.mem[(q + 3) as usize].int() - FIRST_OCTANT) as usize]);
q = self.mem[q as usize].rh();
while self.mem[self.mem[q as usize].rh() as usize].b0() == ENDPOINT {
self.print_char(32);
self.print(self.octant_dir[(self.mem[(q + 3) as usize].int() - FIRST_OCTANT) as usize]);
q = self.mem[q as usize].rh();
}
self.print_char(41);
}
self.print_char(32);
self.print(self.octant_dir[(self.mem[(q + 3) as usize].int() - FIRST_OCTANT) as usize]);
q = MEM_MIN;
}
} else {
if q == MEM_MIN {
q = p;
}
}
p = self.mem[p as usize].rh();
if p == f { break; } }
self.print_char(32);
self.print_int(self.mem[p as usize].b0() - 1);
if q != MEM_MIN {
if self.mem[self.mem[q as usize].rh() as usize].b0() == ENDPOINT {
self.print(558);
self.print(self.octant_dir[(self.mem[(q + 3) as usize].int() - FIRST_OCTANT) as usize]);
q = self.mem[q as usize].rh();
while self.mem[self.mem[q as usize].rh() as usize].b0() == ENDPOINT {
self.print_char(32);
self.print(self.octant_dir[(self.mem[(q + 3) as usize].int() - FIRST_OCTANT) as usize]);
q = self.mem[q as usize].rh();
}
self.print_char(41);
}
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(s);
}

pub fn remove_cubic(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
q = self.mem[p as usize].rh();
let t1 = p as usize;
let t2 = self.mem[q as usize].b1();
self.mem[t1].set_b1(t2);
let t3 = p as usize;
let t4 = self.mem[q as usize].rh();
self.mem[t3].set_rh(t4);
let t5 = (p + 1) as usize;
let t6 = self.mem[(q + 1) as usize].int();
self.mem[t5].set_int(t6);
let t7 = (p + 2) as usize;
let t8 = self.mem[(q + 2) as usize].int();
self.mem[t7].set_int(t8);
let t9 = (p + 5) as usize;
let t10 = self.mem[(q + 5) as usize].int();
self.mem[t9].set_int(t10);
let t11 = (p + 6) as usize;
let t12 = self.mem[(q + 6) as usize].int();
self.mem[t11].set_int(t12);
self.free_node(q, KNOT_NODE_SIZE);
}

pub fn split_cubic(&mut self, mut p: i32, mut t: i32, mut xq: i32, mut yq: i32) {
let mut v: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = self.mem[p as usize].rh();
r = self.get_node(KNOT_NODE_SIZE);
self.mem[p as usize].set_rh(r);
self.mem[r as usize].set_rh(q);
let t3 = r as usize;
let t4 = self.mem[q as usize].b0();
self.mem[t3].set_b0(t4);
let t5 = r as usize;
let t6 = self.mem[p as usize].b1();
self.mem[t5].set_b1(t6);
v = self.mem[(p + 5) as usize].int() - self.take_fraction(self.mem[(p + 5) as usize].int() - self.mem[(q + 3) as usize].int(), t);
let t7 = self.mem[(p + 1) as usize].int() - self.take_fraction(self.mem[(p + 1) as usize].int() - self.mem[(p + 5) as usize].int(), t);
let t8 = (p + 5) as usize;
self.mem[t8].set_int(t7);
let t9 = self.mem[(q + 3) as usize].int() - self.take_fraction(self.mem[(q + 3) as usize].int() - xq, t);
let t10 = (q + 3) as usize;
self.mem[t10].set_int(t9);
let t11 = self.mem[(p + 5) as usize].int() - self.take_fraction(self.mem[(p + 5) as usize].int() - v, t);
let t12 = (r + 3) as usize;
self.mem[t12].set_int(t11);
let t13 = v - self.take_fraction(v - self.mem[(q + 3) as usize].int(), t);
let t14 = (r + 5) as usize;
self.mem[t14].set_int(t13);
let t15 = self.mem[(r + 3) as usize].int() - self.take_fraction(self.mem[(r + 3) as usize].int() - self.mem[(r + 5) as usize].int(), t);
let t16 = (r + 1) as usize;
self.mem[t16].set_int(t15);
v = self.mem[(p + 6) as usize].int() - self.take_fraction(self.mem[(p + 6) as usize].int() - self.mem[(q + 4) as usize].int(), t);
let t17 = self.mem[(p + 2) as usize].int() - self.take_fraction(self.mem[(p + 2) as usize].int() - self.mem[(p + 6) as usize].int(), t);
let t18 = (p + 6) as usize;
self.mem[t18].set_int(t17);
let t19 = self.mem[(q + 4) as usize].int() - self.take_fraction(self.mem[(q + 4) as usize].int() - yq, t);
let t20 = (q + 4) as usize;
self.mem[t20].set_int(t19);
let t21 = self.mem[(p + 6) as usize].int() - self.take_fraction(self.mem[(p + 6) as usize].int() - v, t);
let t22 = (r + 4) as usize;
self.mem[t22].set_int(t21);
let t23 = v - self.take_fraction(v - self.mem[(q + 4) as usize].int(), t);
let t24 = (r + 6) as usize;
self.mem[t24].set_int(t23);
let t25 = self.mem[(r + 4) as usize].int() - self.take_fraction(self.mem[(r + 4) as usize].int() - self.mem[(r + 6) as usize].int(), t);
let t26 = (r + 2) as usize;
self.mem[t26].set_int(t25);
}

pub fn quadrant_subdivide(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut first_x: i32 = Default::default();
let mut first_y: i32 = Default::default();
let mut del1: i32 = Default::default();
let mut del2: i32 = Default::default();
let mut del3: i32 = Default::default();
let mut del: i32 = Default::default();
let mut dmax: i32 = Default::default();
let mut t: i32 = Default::default();
let mut dest_x: i32 = Default::default();
let mut dest_y: i32 = Default::default();
let mut constant_x: bool = Default::default();
p = self.cur_spec;
first_x = self.mem[(self.cur_spec + 1) as usize].int();
first_y = self.mem[(self.cur_spec + 2) as usize].int();
'exit_on1: {
loop {
'continue_again2: loop {
q = self.mem[p as usize].rh();
if q == self.cur_spec {
dest_x = first_x;
dest_y = first_y;
} else {
dest_x = self.mem[(q + 1) as usize].int();
dest_y = self.mem[(q + 2) as usize].int();
}
del1 = self.mem[(p + 5) as usize].int() - self.mem[(p + 1) as usize].int();
del2 = self.mem[(q + 3) as usize].int() - self.mem[(p + 5) as usize].int();
del3 = dest_x - self.mem[(q + 3) as usize].int();
if del1 != 0 {
del = del1;
} else {
if del2 != 0 {
del = del2;
} else {
del = del3;
}
}
if del != 0 {
dmax = del1.abs();
if del2.abs() > dmax {
dmax = del2.abs();
}
if del3.abs() > dmax {
dmax = del3.abs();
}
while dmax < 134217728 {
dmax = dmax + dmax;
del1 = del1 + del1;
del2 = del2 + del2;
del3 = del3 + del3;
}
}
if del == 0 {
constant_x = true;
} else {
constant_x = false;
if del < 0 {
let t3 = (p + 1) as usize;
let t4 = -self.mem[(p + 1) as usize].int();
self.mem[t3].set_int(t4);
let t5 = (p + 5) as usize;
let t6 = -self.mem[(p + 5) as usize].int();
self.mem[t5].set_int(t6);
let t7 = (q + 3) as usize;
let t8 = -self.mem[(q + 3) as usize].int();
self.mem[t7].set_int(t8);
del1 = -del1;
del2 = -del2;
del3 = -del3;
dest_x = -dest_x;
self.mem[p as usize].set_b1(FIRST_OCTANT + NEGATE_X);
}
t = self.crossing_point(del1, del2, del3);
if t < 268435456 {
self.split_cubic(p, t, dest_x, dest_y);
r = self.mem[p as usize].rh();
if self.mem[r as usize].b1() > NEGATE_X {
self.mem[r as usize].set_b1(FIRST_OCTANT);
} else {
self.mem[r as usize].set_b1(FIRST_OCTANT + NEGATE_X);
}
if self.mem[(r + 1) as usize].int() < self.mem[(p + 1) as usize].int() {
let t12 = (r + 1) as usize;
let t13 = self.mem[(p + 1) as usize].int();
self.mem[t12].set_int(t13);
}
let t14 = (r + 3) as usize;
let t15 = self.mem[(r + 1) as usize].int();
self.mem[t14].set_int(t15);
if self.mem[(p + 5) as usize].int() > self.mem[(r + 1) as usize].int() {
let t16 = (p + 5) as usize;
let t17 = self.mem[(r + 1) as usize].int();
self.mem[t16].set_int(t17);
}
let t18 = (r + 1) as usize;
let t19 = -self.mem[(r + 1) as usize].int();
self.mem[t18].set_int(t19);
let t20 = (r + 5) as usize;
let t21 = self.mem[(r + 1) as usize].int();
self.mem[t20].set_int(t21);
let t22 = (q + 3) as usize;
let t23 = -self.mem[(q + 3) as usize].int();
self.mem[t22].set_int(t23);
dest_x = -dest_x;
del2 = del2 - self.take_fraction(del2 - del3, t);
if del2 > 0 {
del2 = 0;
}
t = self.crossing_point(0, -del2, -del3);
if t < 268435456 {
self.split_cubic(r, t, dest_x, dest_y);
s = self.mem[r as usize].rh();
if self.mem[(s + 1) as usize].int() < dest_x {
self.mem[(s + 1) as usize].set_int(dest_x);
}
if self.mem[(s + 1) as usize].int() < self.mem[(r + 1) as usize].int() {
let t25 = (s + 1) as usize;
let t26 = self.mem[(r + 1) as usize].int();
self.mem[t25].set_int(t26);
}
let t27 = s as usize;
let t28 = self.mem[p as usize].b1();
self.mem[t27].set_b1(t28);
let t29 = (s + 3) as usize;
let t30 = self.mem[(s + 1) as usize].int();
self.mem[t29].set_int(t30);
if self.mem[(q + 3) as usize].int() < dest_x {
self.mem[(q + 3) as usize].set_int(-dest_x);
} else {
if self.mem[(q + 3) as usize].int() > self.mem[(s + 1) as usize].int() {
let t32 = (q + 3) as usize;
let t33 = -self.mem[(s + 1) as usize].int();
self.mem[t32].set_int(t33);
} else {
let t34 = (q + 3) as usize;
let t35 = -self.mem[(q + 3) as usize].int();
self.mem[t34].set_int(t35);
}
}
let t36 = (s + 1) as usize;
let t37 = -self.mem[(s + 1) as usize].int();
self.mem[t36].set_int(t37);
let t38 = (s + 5) as usize;
let t39 = self.mem[(s + 1) as usize].int();
self.mem[t38].set_int(t39);
} else {
if self.mem[(r + 1) as usize].int() > dest_x {
self.mem[(r + 1) as usize].set_int(dest_x);
let t41 = (r + 3) as usize;
let t42 = -self.mem[(r + 1) as usize].int();
self.mem[t41].set_int(t42);
let t43 = (r + 5) as usize;
let t44 = self.mem[(r + 1) as usize].int();
self.mem[t43].set_int(t44);
}
if self.mem[(q + 3) as usize].int() > dest_x {
self.mem[(q + 3) as usize].set_int(dest_x);
} else {
if self.mem[(q + 3) as usize].int() < self.mem[(r + 1) as usize].int() {
let t46 = (q + 3) as usize;
let t47 = self.mem[(r + 1) as usize].int();
self.mem[t46].set_int(t47);
}
}
}
}
}
pp = p;
loop {
qq = self.mem[pp as usize].rh();
self.abnegate(self.mem[(qq + 1) as usize].int(), self.mem[(qq + 2) as usize].int(), self.mem[qq as usize].b1(), self.mem[pp as usize].b1());
dest_x = self.cur_x;
dest_y = self.cur_y;
del1 = self.mem[(pp + 6) as usize].int() - self.mem[(pp + 2) as usize].int();
del2 = self.mem[(qq + 4) as usize].int() - self.mem[(pp + 6) as usize].int();
del3 = dest_y - self.mem[(qq + 4) as usize].int();
if del1 != 0 {
del = del1;
} else {
if del2 != 0 {
del = del2;
} else {
del = del3;
}
}
if del != 0 {
dmax = del1.abs();
if del2.abs() > dmax {
dmax = del2.abs();
}
if del3.abs() > dmax {
dmax = del3.abs();
}
while dmax < 134217728 {
dmax = dmax + dmax;
del1 = del1 + del1;
del2 = del2 + del2;
del3 = del3 + del3;
}
}
if del != 0 {
if del < 0 {
let t48 = (pp + 2) as usize;
let t49 = -self.mem[(pp + 2) as usize].int();
self.mem[t48].set_int(t49);
let t50 = (pp + 6) as usize;
let t51 = -self.mem[(pp + 6) as usize].int();
self.mem[t50].set_int(t51);
let t52 = (qq + 4) as usize;
let t53 = -self.mem[(qq + 4) as usize].int();
self.mem[t52].set_int(t53);
del1 = -del1;
del2 = -del2;
del3 = -del3;
dest_y = -dest_y;
let t54 = pp as usize;
let t55 = self.mem[pp as usize].b1() + NEGATE_Y;
self.mem[t54].set_b1(t55);
}
t = self.crossing_point(del1, del2, del3);
if t < 268435456 {
self.split_cubic(pp, t, dest_x, dest_y);
r = self.mem[pp as usize].rh();
if self.mem[r as usize].b1() > NEGATE_Y {
let t56 = r as usize;
let t57 = self.mem[r as usize].b1() - NEGATE_Y;
self.mem[t56].set_b1(t57);
} else {
let t58 = r as usize;
let t59 = self.mem[r as usize].b1() + NEGATE_Y;
self.mem[t58].set_b1(t59);
}
if self.mem[(r + 2) as usize].int() < self.mem[(pp + 2) as usize].int() {
let t60 = (r + 2) as usize;
let t61 = self.mem[(pp + 2) as usize].int();
self.mem[t60].set_int(t61);
}
let t62 = (r + 4) as usize;
let t63 = self.mem[(r + 2) as usize].int();
self.mem[t62].set_int(t63);
if self.mem[(pp + 6) as usize].int() > self.mem[(r + 2) as usize].int() {
let t64 = (pp + 6) as usize;
let t65 = self.mem[(r + 2) as usize].int();
self.mem[t64].set_int(t65);
}
let t66 = (r + 2) as usize;
let t67 = -self.mem[(r + 2) as usize].int();
self.mem[t66].set_int(t67);
let t68 = (r + 6) as usize;
let t69 = self.mem[(r + 2) as usize].int();
self.mem[t68].set_int(t69);
let t70 = (qq + 4) as usize;
let t71 = -self.mem[(qq + 4) as usize].int();
self.mem[t70].set_int(t71);
dest_y = -dest_y;
if self.mem[(r + 1) as usize].int() < self.mem[(pp + 1) as usize].int() {
let t72 = (r + 1) as usize;
let t73 = self.mem[(pp + 1) as usize].int();
self.mem[t72].set_int(t73);
} else {
if self.mem[(r + 1) as usize].int() > dest_x {
self.mem[(r + 1) as usize].set_int(dest_x);
}
}
if self.mem[(r + 3) as usize].int() > self.mem[(r + 1) as usize].int() {
let t75 = (r + 3) as usize;
let t76 = self.mem[(r + 1) as usize].int();
self.mem[t75].set_int(t76);
if self.mem[(pp + 5) as usize].int() > self.mem[(r + 1) as usize].int() {
let t77 = (pp + 5) as usize;
let t78 = self.mem[(r + 1) as usize].int();
self.mem[t77].set_int(t78);
}
}
if self.mem[(r + 5) as usize].int() < self.mem[(r + 1) as usize].int() {
let t79 = (r + 5) as usize;
let t80 = self.mem[(r + 1) as usize].int();
self.mem[t79].set_int(t80);
if self.mem[(qq + 3) as usize].int() < self.mem[(r + 1) as usize].int() {
let t81 = (qq + 3) as usize;
let t82 = self.mem[(r + 1) as usize].int();
self.mem[t81].set_int(t82);
}
}
del2 = del2 - self.take_fraction(del2 - del3, t);
if del2 > 0 {
del2 = 0;
}
t = self.crossing_point(0, -del2, -del3);
if t < 268435456 {
self.split_cubic(r, t, dest_x, dest_y);
s = self.mem[r as usize].rh();
if self.mem[(s + 2) as usize].int() < dest_y {
self.mem[(s + 2) as usize].set_int(dest_y);
}
if self.mem[(s + 2) as usize].int() < self.mem[(r + 2) as usize].int() {
let t84 = (s + 2) as usize;
let t85 = self.mem[(r + 2) as usize].int();
self.mem[t84].set_int(t85);
}
let t86 = s as usize;
let t87 = self.mem[pp as usize].b1();
self.mem[t86].set_b1(t87);
let t88 = (s + 4) as usize;
let t89 = self.mem[(s + 2) as usize].int();
self.mem[t88].set_int(t89);
if self.mem[(qq + 4) as usize].int() < dest_y {
self.mem[(qq + 4) as usize].set_int(-dest_y);
} else {
if self.mem[(qq + 4) as usize].int() > self.mem[(s + 2) as usize].int() {
let t91 = (qq + 4) as usize;
let t92 = -self.mem[(s + 2) as usize].int();
self.mem[t91].set_int(t92);
} else {
let t93 = (qq + 4) as usize;
let t94 = -self.mem[(qq + 4) as usize].int();
self.mem[t93].set_int(t94);
}
}
let t95 = (s + 2) as usize;
let t96 = -self.mem[(s + 2) as usize].int();
self.mem[t95].set_int(t96);
let t97 = (s + 6) as usize;
let t98 = self.mem[(s + 2) as usize].int();
self.mem[t97].set_int(t98);
if self.mem[(s + 1) as usize].int() < self.mem[(r + 1) as usize].int() {
let t99 = (s + 1) as usize;
let t100 = self.mem[(r + 1) as usize].int();
self.mem[t99].set_int(t100);
} else {
if self.mem[(s + 1) as usize].int() > dest_x {
self.mem[(s + 1) as usize].set_int(dest_x);
}
}
if self.mem[(s + 3) as usize].int() > self.mem[(s + 1) as usize].int() {
let t102 = (s + 3) as usize;
let t103 = self.mem[(s + 1) as usize].int();
self.mem[t102].set_int(t103);
if self.mem[(r + 5) as usize].int() > self.mem[(s + 1) as usize].int() {
let t104 = (r + 5) as usize;
let t105 = self.mem[(s + 1) as usize].int();
self.mem[t104].set_int(t105);
}
}
if self.mem[(s + 5) as usize].int() < self.mem[(s + 1) as usize].int() {
let t106 = (s + 5) as usize;
let t107 = self.mem[(s + 1) as usize].int();
self.mem[t106].set_int(t107);
if self.mem[(qq + 3) as usize].int() < self.mem[(s + 1) as usize].int() {
let t108 = (qq + 3) as usize;
let t109 = self.mem[(s + 1) as usize].int();
self.mem[t108].set_int(t109);
}
}
} else {
if self.mem[(r + 2) as usize].int() > dest_y {
self.mem[(r + 2) as usize].set_int(dest_y);
let t111 = (r + 4) as usize;
let t112 = -self.mem[(r + 2) as usize].int();
self.mem[t111].set_int(t112);
let t113 = (r + 6) as usize;
let t114 = self.mem[(r + 2) as usize].int();
self.mem[t113].set_int(t114);
}
if self.mem[(qq + 4) as usize].int() > dest_y {
self.mem[(qq + 4) as usize].set_int(dest_y);
} else {
if self.mem[(qq + 4) as usize].int() < self.mem[(r + 2) as usize].int() {
let t116 = (qq + 4) as usize;
let t117 = self.mem[(r + 2) as usize].int();
self.mem[t116].set_int(t117);
}
}
}
}
} else {
if constant_x {
if q != p {
self.remove_cubic(p);
if self.cur_spec != q {
continue 'continue_again2;
} else {
self.cur_spec = p;
break 'exit_on1;
}
}
} else {
if !(self.mem[pp as usize].b1() & 1 != 0) {
let t118 = (pp + 2) as usize;
let t119 = -self.mem[(pp + 2) as usize].int();
self.mem[t118].set_int(t119);
let t120 = (pp + 6) as usize;
let t121 = -self.mem[(pp + 6) as usize].int();
self.mem[t120].set_int(t121);
let t122 = (qq + 4) as usize;
let t123 = -self.mem[(qq + 4) as usize].int();
self.mem[t122].set_int(t123);
del1 = -del1;
del2 = -del2;
del3 = -del3;
dest_y = -dest_y;
let t124 = pp as usize;
let t125 = self.mem[pp as usize].b1() + NEGATE_Y;
self.mem[t124].set_b1(t125);
}
}
}
pp = qq;
if pp == q { break; } }
break; }
if constant_x {
pp = p;
loop {
qq = self.mem[pp as usize].rh();
if self.mem[pp as usize].b1() > NEGATE_Y {
let t126 = pp as usize;
let t127 = self.mem[pp as usize].b1() + NEGATE_X;
self.mem[t126].set_b1(t127);
let t128 = (pp + 1) as usize;
let t129 = -self.mem[(pp + 1) as usize].int();
self.mem[t128].set_int(t129);
let t130 = (pp + 5) as usize;
let t131 = -self.mem[(pp + 5) as usize].int();
self.mem[t130].set_int(t131);
let t132 = (qq + 3) as usize;
let t133 = -self.mem[(qq + 3) as usize].int();
self.mem[t132].set_int(t133);
}
pp = qq;
if pp == q { break; } }
}
p = q;
if p == self.cur_spec { break; } }
}
}

pub fn octant_subdivide(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut del1: i32 = Default::default();
let mut del2: i32 = Default::default();
let mut del3: i32 = Default::default();
let mut del: i32 = Default::default();
let mut dmax: i32 = Default::default();
let mut t: i32 = Default::default();
let mut dest_x: i32 = Default::default();
let mut dest_y: i32 = Default::default();
p = self.cur_spec;
loop {
q = self.mem[p as usize].rh();
let t1 = (p + 1) as usize;
let t2 = self.mem[(p + 1) as usize].int() - self.mem[(p + 2) as usize].int();
self.mem[t1].set_int(t2);
let t3 = (p + 5) as usize;
let t4 = self.mem[(p + 5) as usize].int() - self.mem[(p + 6) as usize].int();
self.mem[t3].set_int(t4);
let t5 = (q + 3) as usize;
let t6 = self.mem[(q + 3) as usize].int() - self.mem[(q + 4) as usize].int();
self.mem[t5].set_int(t6);
if q == self.cur_spec {
self.unskew(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int(), self.mem[q as usize].b1());
self.skew(self.cur_x, self.cur_y, self.mem[p as usize].b1());
dest_x = self.cur_x;
dest_y = self.cur_y;
} else {
self.abnegate(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int(), self.mem[q as usize].b1(), self.mem[p as usize].b1());
dest_x = self.cur_x - self.cur_y;
dest_y = self.cur_y;
}
del1 = self.mem[(p + 5) as usize].int() - self.mem[(p + 1) as usize].int();
del2 = self.mem[(q + 3) as usize].int() - self.mem[(p + 5) as usize].int();
del3 = dest_x - self.mem[(q + 3) as usize].int();
if del1 != 0 {
del = del1;
} else {
if del2 != 0 {
del = del2;
} else {
del = del3;
}
}
if del != 0 {
dmax = del1.abs();
if del2.abs() > dmax {
dmax = del2.abs();
}
if del3.abs() > dmax {
dmax = del3.abs();
}
while dmax < 134217728 {
dmax = dmax + dmax;
del1 = del1 + del1;
del2 = del2 + del2;
del3 = del3 + del3;
}
}
if del != 0 {
if del < 0 {
let t7 = (p + 2) as usize;
let t8 = self.mem[(p + 1) as usize].int() + self.mem[(p + 2) as usize].int();
self.mem[t7].set_int(t8);
let t9 = (p + 1) as usize;
let t10 = -self.mem[(p + 1) as usize].int();
self.mem[t9].set_int(t10);
let t11 = (p + 6) as usize;
let t12 = self.mem[(p + 5) as usize].int() + self.mem[(p + 6) as usize].int();
self.mem[t11].set_int(t12);
let t13 = (p + 5) as usize;
let t14 = -self.mem[(p + 5) as usize].int();
self.mem[t13].set_int(t14);
let t15 = (q + 4) as usize;
let t16 = self.mem[(q + 3) as usize].int() + self.mem[(q + 4) as usize].int();
self.mem[t15].set_int(t16);
let t17 = (q + 3) as usize;
let t18 = -self.mem[(q + 3) as usize].int();
self.mem[t17].set_int(t18);
del1 = -del1;
del2 = -del2;
del3 = -del3;
dest_y = dest_x + dest_y;
dest_x = -dest_x;
let t19 = p as usize;
let t20 = self.mem[p as usize].b1() + SWITCH_X_AND_Y;
self.mem[t19].set_b1(t20);
}
t = self.crossing_point(del1, del2, del3);
if t < 268435456 {
self.split_cubic(p, t, dest_x, dest_y);
r = self.mem[p as usize].rh();
if self.mem[r as usize].b1() > SWITCH_X_AND_Y {
let t21 = r as usize;
let t22 = self.mem[r as usize].b1() - SWITCH_X_AND_Y;
self.mem[t21].set_b1(t22);
} else {
let t23 = r as usize;
let t24 = self.mem[r as usize].b1() + SWITCH_X_AND_Y;
self.mem[t23].set_b1(t24);
}
if self.mem[(r + 2) as usize].int() < self.mem[(p + 2) as usize].int() {
let t25 = (r + 2) as usize;
let t26 = self.mem[(p + 2) as usize].int();
self.mem[t25].set_int(t26);
} else {
if self.mem[(r + 2) as usize].int() > dest_y {
self.mem[(r + 2) as usize].set_int(dest_y);
}
}
if (self.mem[(p + 1) as usize].int() + self.mem[(r + 2) as usize].int()) > (dest_x + dest_y) {
let t28 = (r + 2) as usize;
let t29 = (dest_x + dest_y) - self.mem[(p + 1) as usize].int();
self.mem[t28].set_int(t29);
}
if self.mem[(r + 4) as usize].int() > self.mem[(r + 2) as usize].int() {
let t30 = (r + 4) as usize;
let t31 = self.mem[(r + 2) as usize].int();
self.mem[t30].set_int(t31);
if self.mem[(p + 6) as usize].int() > self.mem[(r + 2) as usize].int() {
let t32 = (p + 6) as usize;
let t33 = self.mem[(r + 2) as usize].int();
self.mem[t32].set_int(t33);
}
}
if self.mem[(r + 6) as usize].int() < self.mem[(r + 2) as usize].int() {
let t34 = (r + 6) as usize;
let t35 = self.mem[(r + 2) as usize].int();
self.mem[t34].set_int(t35);
if self.mem[(q + 4) as usize].int() < self.mem[(r + 2) as usize].int() {
let t36 = (q + 4) as usize;
let t37 = self.mem[(r + 2) as usize].int();
self.mem[t36].set_int(t37);
}
}
if self.mem[(r + 1) as usize].int() < self.mem[(p + 1) as usize].int() {
let t38 = (r + 1) as usize;
let t39 = self.mem[(p + 1) as usize].int();
self.mem[t38].set_int(t39);
} else {
if (self.mem[(r + 1) as usize].int() + self.mem[(r + 2) as usize].int()) > (dest_x + dest_y) {
let t40 = (r + 1) as usize;
let t41 = (dest_x + dest_y) - self.mem[(r + 2) as usize].int();
self.mem[t40].set_int(t41);
}
}
let t42 = (r + 3) as usize;
let t43 = self.mem[(r + 1) as usize].int();
self.mem[t42].set_int(t43);
if self.mem[(p + 5) as usize].int() > self.mem[(r + 1) as usize].int() {
let t44 = (p + 5) as usize;
let t45 = self.mem[(r + 1) as usize].int();
self.mem[t44].set_int(t45);
}
let t46 = (r + 2) as usize;
let t47 = self.mem[(r + 2) as usize].int() + self.mem[(r + 1) as usize].int();
self.mem[t46].set_int(t47);
let t48 = (r + 6) as usize;
let t49 = self.mem[(r + 6) as usize].int() + self.mem[(r + 1) as usize].int();
self.mem[t48].set_int(t49);
let t50 = (r + 1) as usize;
let t51 = -self.mem[(r + 1) as usize].int();
self.mem[t50].set_int(t51);
let t52 = (r + 5) as usize;
let t53 = self.mem[(r + 1) as usize].int();
self.mem[t52].set_int(t53);
let t54 = (q + 4) as usize;
let t55 = self.mem[(q + 4) as usize].int() + self.mem[(q + 3) as usize].int();
self.mem[t54].set_int(t55);
let t56 = (q + 3) as usize;
let t57 = -self.mem[(q + 3) as usize].int();
self.mem[t56].set_int(t57);
dest_y = dest_y + dest_x;
dest_x = -dest_x;
if self.mem[(r + 6) as usize].int() < self.mem[(r + 2) as usize].int() {
let t58 = (r + 6) as usize;
let t59 = self.mem[(r + 2) as usize].int();
self.mem[t58].set_int(t59);
if self.mem[(q + 4) as usize].int() < self.mem[(r + 2) as usize].int() {
let t60 = (q + 4) as usize;
let t61 = self.mem[(r + 2) as usize].int();
self.mem[t60].set_int(t61);
}
}
del2 = del2 - self.take_fraction(del2 - del3, t);
if del2 > 0 {
del2 = 0;
}
t = self.crossing_point(0, -del2, -del3);
if t < 268435456 {
self.split_cubic(r, t, dest_x, dest_y);
s = self.mem[r as usize].rh();
if self.mem[(s + 2) as usize].int() < self.mem[(r + 2) as usize].int() {
let t62 = (s + 2) as usize;
let t63 = self.mem[(r + 2) as usize].int();
self.mem[t62].set_int(t63);
} else {
if self.mem[(s + 2) as usize].int() > dest_y {
self.mem[(s + 2) as usize].set_int(dest_y);
}
}
if (self.mem[(r + 1) as usize].int() + self.mem[(s + 2) as usize].int()) > (dest_x + dest_y) {
let t65 = (s + 2) as usize;
let t66 = (dest_x + dest_y) - self.mem[(r + 1) as usize].int();
self.mem[t65].set_int(t66);
}
if self.mem[(s + 4) as usize].int() > self.mem[(s + 2) as usize].int() {
let t67 = (s + 4) as usize;
let t68 = self.mem[(s + 2) as usize].int();
self.mem[t67].set_int(t68);
if self.mem[(r + 6) as usize].int() > self.mem[(s + 2) as usize].int() {
let t69 = (r + 6) as usize;
let t70 = self.mem[(s + 2) as usize].int();
self.mem[t69].set_int(t70);
}
}
if self.mem[(s + 6) as usize].int() < self.mem[(s + 2) as usize].int() {
let t71 = (s + 6) as usize;
let t72 = self.mem[(s + 2) as usize].int();
self.mem[t71].set_int(t72);
if self.mem[(q + 4) as usize].int() < self.mem[(s + 2) as usize].int() {
let t73 = (q + 4) as usize;
let t74 = self.mem[(s + 2) as usize].int();
self.mem[t73].set_int(t74);
}
}
if (self.mem[(s + 1) as usize].int() + self.mem[(s + 2) as usize].int()) > (dest_x + dest_y) {
let t75 = (s + 1) as usize;
let t76 = (dest_x + dest_y) - self.mem[(s + 2) as usize].int();
self.mem[t75].set_int(t76);
} else {
if self.mem[(s + 1) as usize].int() < dest_x {
self.mem[(s + 1) as usize].set_int(dest_x);
}
if self.mem[(s + 1) as usize].int() < self.mem[(r + 1) as usize].int() {
let t78 = (s + 1) as usize;
let t79 = self.mem[(r + 1) as usize].int();
self.mem[t78].set_int(t79);
}
}
let t80 = s as usize;
let t81 = self.mem[p as usize].b1();
self.mem[t80].set_b1(t81);
let t82 = (s + 3) as usize;
let t83 = self.mem[(s + 1) as usize].int();
self.mem[t82].set_int(t83);
if self.mem[(q + 3) as usize].int() < dest_x {
let t84 = (q + 4) as usize;
let t85 = self.mem[(q + 4) as usize].int() + dest_x;
self.mem[t84].set_int(t85);
self.mem[(q + 3) as usize].set_int(-dest_x);
} else {
if self.mem[(q + 3) as usize].int() > self.mem[(s + 1) as usize].int() {
let t87 = (q + 4) as usize;
let t88 = self.mem[(q + 4) as usize].int() + self.mem[(s + 1) as usize].int();
self.mem[t87].set_int(t88);
let t89 = (q + 3) as usize;
let t90 = -self.mem[(s + 1) as usize].int();
self.mem[t89].set_int(t90);
} else {
let t91 = (q + 4) as usize;
let t92 = self.mem[(q + 4) as usize].int() + self.mem[(q + 3) as usize].int();
self.mem[t91].set_int(t92);
let t93 = (q + 3) as usize;
let t94 = -self.mem[(q + 3) as usize].int();
self.mem[t93].set_int(t94);
}
}
let t95 = (s + 2) as usize;
let t96 = self.mem[(s + 2) as usize].int() + self.mem[(s + 1) as usize].int();
self.mem[t95].set_int(t96);
let t97 = (s + 6) as usize;
let t98 = self.mem[(s + 6) as usize].int() + self.mem[(s + 1) as usize].int();
self.mem[t97].set_int(t98);
let t99 = (s + 1) as usize;
let t100 = -self.mem[(s + 1) as usize].int();
self.mem[t99].set_int(t100);
let t101 = (s + 5) as usize;
let t102 = self.mem[(s + 1) as usize].int();
self.mem[t101].set_int(t102);
if self.mem[(s + 6) as usize].int() < self.mem[(s + 2) as usize].int() {
let t103 = (s + 6) as usize;
let t104 = self.mem[(s + 2) as usize].int();
self.mem[t103].set_int(t104);
if self.mem[(q + 4) as usize].int() < self.mem[(s + 2) as usize].int() {
let t105 = (q + 4) as usize;
let t106 = self.mem[(s + 2) as usize].int();
self.mem[t105].set_int(t106);
}
}
} else {
if self.mem[(r + 1) as usize].int() > dest_x {
self.mem[(r + 1) as usize].set_int(dest_x);
let t108 = (r + 3) as usize;
let t109 = -self.mem[(r + 1) as usize].int();
self.mem[t108].set_int(t109);
let t110 = (r + 5) as usize;
let t111 = self.mem[(r + 1) as usize].int();
self.mem[t110].set_int(t111);
}
if self.mem[(q + 3) as usize].int() > dest_x {
self.mem[(q + 3) as usize].set_int(dest_x);
} else {
if self.mem[(q + 3) as usize].int() < self.mem[(r + 1) as usize].int() {
let t113 = (q + 3) as usize;
let t114 = self.mem[(r + 1) as usize].int();
self.mem[t113].set_int(t114);
}
}
}
}
}
p = q;
if p == self.cur_spec { break; } }
}

pub fn make_safe(&mut self) {
let mut k: i32 = Default::default();
let mut all_safe: bool = Default::default();
let mut next_a: i32 = Default::default();
let mut delta_a: i32 = Default::default();
let mut delta_b: i32 = Default::default();
let t1 = self.cur_rounding_ptr as usize;
let t2 = self.before[0];
self.before[t1] = t2;
let t3 = self.cur_rounding_ptr as usize;
let t4 = self.node_to_round[0];
self.node_to_round[t3] = t4;
loop {
let t5 = self.cur_rounding_ptr as usize;
let t6 = self.after[0];
self.after[t5] = t6;
all_safe = true;
next_a = self.after[0];
for t7 in 0..=self.cur_rounding_ptr - 1 { k = t7;
delta_b = self.before[(k + 1) as usize] - self.before[k as usize];
if delta_b >= 0 {
delta_a = self.after[(k + 1) as usize] - next_a;
} else {
delta_a = next_a - self.after[(k + 1) as usize];
}
next_a = self.after[(k + 1) as usize];
if (delta_a < 0) || (delta_a > (delta_b + delta_b).abs()) {
all_safe = false;
let t8 = k as usize;
let t9 = self.before[k as usize];
self.after[t8] = t9;
if k == (self.cur_rounding_ptr - 1) {
let t10 = 0;
let t11 = self.before[0];
self.after[t10] = t11;
} else {
let t12 = (k + 1) as usize;
let t13 = self.before[(k + 1) as usize];
self.after[t12] = t13;
}
}
}
if all_safe { break; } }
}

pub fn before_and_after(&mut self, mut b: i32, mut a: i32, mut p: i32) {
if self.cur_rounding_ptr == self.max_rounding_ptr {
if self.max_rounding_ptr < MAX_WIGGLE {
self.max_rounding_ptr = self.max_rounding_ptr + 1;
} else {
self.overflow(568, MAX_WIGGLE);
}
}
let t1 = self.cur_rounding_ptr as usize;
self.after[t1] = a;
let t2 = self.cur_rounding_ptr as usize;
self.before[t2] = b;
let t3 = self.cur_rounding_ptr as usize;
self.node_to_round[t3] = p;
self.cur_rounding_ptr = self.cur_rounding_ptr + 1;
}

pub fn good_val(&mut self, mut b: i32, mut o: i32) -> i32 {
let mut result: i32 = Default::default();
let mut a: i32 = Default::default();
a = b + o;
if a >= 0 {
a = (a - (a % self.cur_gran)) - o;
} else {
a = (((a + ((-(a + 1)) % self.cur_gran)) - self.cur_gran) + 1) - o;
}
if (b - a) < ((a + self.cur_gran) - b) {
result = a;
} else {
result = a + self.cur_gran;
}
result }

pub fn compromise(&mut self, mut u: i32, mut v: i32) -> i32 {
let mut result: i32 = Default::default();
result = self.good_val(u + u, (-u) - v) / 2;
result }

pub fn xy_round(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut b: i32 = Default::default();
let mut a: i32 = Default::default();
let mut pen_edge: i32 = Default::default();
let mut alpha: i32 = Default::default();
self.cur_gran = self.internal[(GRANULARITY - 1) as usize].abs();
if self.cur_gran == 0 {
self.cur_gran = 65536;
}
p = self.cur_spec;
self.cur_rounding_ptr = 0;
loop {
q = self.mem[p as usize].rh();
if (self.mem[p as usize].b1() & 1 != 0) != (self.mem[q as usize].b1() & 1 != 0) {
if (self.mem[q as usize].b1() & 1 != 0) {
b = self.mem[(q + 1) as usize].int();
} else {
b = -self.mem[(q + 1) as usize].int();
}
if ((self.mem[(q + 1) as usize].int() - self.mem[(q + 5) as usize].int()).abs() < 655) || ((self.mem[(q + 1) as usize].int() + self.mem[(q + 3) as usize].int()).abs() < 655) {
if self.cur_pen == (MEM_MIN + 3) {
pen_edge = 0;
} else {
if self.cur_path_type == DOUBLE_PATH_CODE {
pen_edge = self.compromise(self.mem[(self.mem[(self.cur_pen + SECOND_OCTANT) as usize].rh() + 2) as usize].int(), self.mem[(self.mem[(self.cur_pen + SEVENTH_OCTANT) as usize].rh() + 2) as usize].int());
} else {
if (self.mem[q as usize].b1() & 1 != 0) {
pen_edge = self.mem[(self.mem[(self.cur_pen + SEVENTH_OCTANT) as usize].rh() + 2) as usize].int();
} else {
pen_edge = self.mem[(self.mem[(self.cur_pen + SECOND_OCTANT) as usize].rh() + 2) as usize].int();
}
}
}
a = self.good_val(b, pen_edge);
} else {
a = b;
}
if a.abs() > self.max_allowed {
if a > 0 {
a = self.max_allowed;
} else {
a = -self.max_allowed;
}
}
self.before_and_after(b, a, q);
}
p = q;
if p == self.cur_spec { break; } }
if self.cur_rounding_ptr > 0 {
self.make_safe();
loop {
self.cur_rounding_ptr = self.cur_rounding_ptr - 1;
if (self.after[self.cur_rounding_ptr as usize] != self.before[self.cur_rounding_ptr as usize]) || (self.after[(self.cur_rounding_ptr + 1) as usize] != self.before[(self.cur_rounding_ptr + 1) as usize]) {
p = self.node_to_round[self.cur_rounding_ptr as usize];
if (self.mem[p as usize].b1() & 1 != 0) {
b = self.before[self.cur_rounding_ptr as usize];
a = self.after[self.cur_rounding_ptr as usize];
} else {
b = -self.before[self.cur_rounding_ptr as usize];
a = -self.after[self.cur_rounding_ptr as usize];
}
if self.before[self.cur_rounding_ptr as usize] == self.before[(self.cur_rounding_ptr + 1) as usize] {
alpha = 268435456;
} else {
alpha = self.make_fraction(self.after[(self.cur_rounding_ptr + 1) as usize] - self.after[self.cur_rounding_ptr as usize], self.before[(self.cur_rounding_ptr + 1) as usize] - self.before[self.cur_rounding_ptr as usize]);
}
loop {
let t1 = self.take_fraction(alpha, self.mem[(p + 1) as usize].int() - b) + a;
let t2 = (p + 1) as usize;
self.mem[t2].set_int(t1);
let t3 = self.take_fraction(alpha, self.mem[(p + 5) as usize].int() - b) + a;
let t4 = (p + 5) as usize;
self.mem[t4].set_int(t3);
p = self.mem[p as usize].rh();
let t5 = self.take_fraction(alpha, self.mem[(p + 3) as usize].int() - b) + a;
let t6 = (p + 3) as usize;
self.mem[t6].set_int(t5);
if p == self.node_to_round[(self.cur_rounding_ptr + 1) as usize] { break; } }
}
if self.cur_rounding_ptr == 0 { break; } }
}
p = self.cur_spec;
self.cur_rounding_ptr = 0;
loop {
q = self.mem[p as usize].rh();
if (self.mem[p as usize].b1() > NEGATE_Y) != (self.mem[q as usize].b1() > NEGATE_Y) {
if self.mem[q as usize].b1() <= NEGATE_Y {
b = self.mem[(q + 2) as usize].int();
} else {
b = -self.mem[(q + 2) as usize].int();
}
if ((self.mem[(q + 2) as usize].int() - self.mem[(q + 6) as usize].int()).abs() < 655) || ((self.mem[(q + 2) as usize].int() + self.mem[(q + 4) as usize].int()).abs() < 655) {
if self.cur_pen == (MEM_MIN + 3) {
pen_edge = 0;
} else {
if self.cur_path_type == DOUBLE_PATH_CODE {
pen_edge = self.compromise(self.mem[(self.mem[(self.cur_pen + FOURTH_OCTANT) as usize].rh() + 2) as usize].int(), self.mem[(self.mem[(self.cur_pen + FIRST_OCTANT) as usize].rh() + 2) as usize].int());
} else {
if self.mem[q as usize].b1() <= NEGATE_Y {
pen_edge = self.mem[(self.mem[(self.cur_pen + FIRST_OCTANT) as usize].rh() + 2) as usize].int();
} else {
pen_edge = self.mem[(self.mem[(self.cur_pen + FOURTH_OCTANT) as usize].rh() + 2) as usize].int();
}
}
}
a = self.good_val(b, pen_edge);
} else {
a = b;
}
if a.abs() > self.max_allowed {
if a > 0 {
a = self.max_allowed;
} else {
a = -self.max_allowed;
}
}
self.before_and_after(b, a, q);
}
p = q;
if p == self.cur_spec { break; } }
if self.cur_rounding_ptr > 0 {
self.make_safe();
loop {
self.cur_rounding_ptr = self.cur_rounding_ptr - 1;
if (self.after[self.cur_rounding_ptr as usize] != self.before[self.cur_rounding_ptr as usize]) || (self.after[(self.cur_rounding_ptr + 1) as usize] != self.before[(self.cur_rounding_ptr + 1) as usize]) {
p = self.node_to_round[self.cur_rounding_ptr as usize];
if self.mem[p as usize].b1() <= NEGATE_Y {
b = self.before[self.cur_rounding_ptr as usize];
a = self.after[self.cur_rounding_ptr as usize];
} else {
b = -self.before[self.cur_rounding_ptr as usize];
a = -self.after[self.cur_rounding_ptr as usize];
}
if self.before[self.cur_rounding_ptr as usize] == self.before[(self.cur_rounding_ptr + 1) as usize] {
alpha = 268435456;
} else {
alpha = self.make_fraction(self.after[(self.cur_rounding_ptr + 1) as usize] - self.after[self.cur_rounding_ptr as usize], self.before[(self.cur_rounding_ptr + 1) as usize] - self.before[self.cur_rounding_ptr as usize]);
}
loop {
let t7 = self.take_fraction(alpha, self.mem[(p + 2) as usize].int() - b) + a;
let t8 = (p + 2) as usize;
self.mem[t8].set_int(t7);
let t9 = self.take_fraction(alpha, self.mem[(p + 6) as usize].int() - b) + a;
let t10 = (p + 6) as usize;
self.mem[t10].set_int(t9);
p = self.mem[p as usize].rh();
let t11 = self.take_fraction(alpha, self.mem[(p + 4) as usize].int() - b) + a;
let t12 = (p + 4) as usize;
self.mem[t12].set_int(t11);
if p == self.node_to_round[(self.cur_rounding_ptr + 1) as usize] { break; } }
}
if self.cur_rounding_ptr == 0 { break; } }
}
}

pub fn diag_round(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut b: i32 = Default::default();
let mut a: i32 = Default::default();
let mut bb: i32 = Default::default();
let mut aa: i32 = Default::default();
let mut d: i32 = Default::default();
let mut c: i32 = Default::default();
let mut dd: i32 = Default::default();
let mut cc: i32 = Default::default();
let mut pen_edge: i32 = Default::default();
let mut alpha: i32 = Default::default();
let mut beta: i32 = Default::default();
let mut next_a: i32 = Default::default();
let mut all_safe: bool = Default::default();
let mut k: i32 = Default::default();
let mut first_x: i32 = Default::default();
let mut first_y: i32 = Default::default();
p = self.cur_spec;
self.cur_rounding_ptr = 0;
loop {
q = self.mem[p as usize].rh();
if self.mem[p as usize].b1() != self.mem[q as usize].b1() {
if self.mem[q as usize].b1() > SWITCH_X_AND_Y {
b = -self.mem[(q + 1) as usize].int();
} else {
b = self.mem[(q + 1) as usize].int();
}
if (self.mem[q as usize].b1() - self.mem[p as usize].b1()).abs() == SWITCH_X_AND_Y {
if ((self.mem[(q + 1) as usize].int() - self.mem[(q + 5) as usize].int()).abs() < 655) || ((self.mem[(q + 1) as usize].int() + self.mem[(q + 3) as usize].int()).abs() < 655) {
if self.cur_pen == (MEM_MIN + 3) {
pen_edge = 0;
} else {
if self.cur_path_type == DOUBLE_PATH_CODE {
match self.mem[q as usize].b1() {
1 | 5 => { // first_octant, second_octant
pen_edge = self.compromise(self.mem[(self.mem[self.mem[(self.cur_pen + FIRST_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int(), -self.mem[(self.mem[self.mem[(self.cur_pen + FIFTH_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int());
}
4 | 8 => { // fifth_octant, sixth_octant
pen_edge = -self.compromise(self.mem[(self.mem[self.mem[(self.cur_pen + FIRST_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int(), -self.mem[(self.mem[self.mem[(self.cur_pen + FIFTH_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int());
}
6 | 2 => { // third_octant, fourth_octant
pen_edge = self.compromise(self.mem[(self.mem[self.mem[(self.cur_pen + FOURTH_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int(), -self.mem[(self.mem[self.mem[(self.cur_pen + EIGHTH_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int());
}
7 | 3 => { // seventh_octant, eighth_octant
pen_edge = -self.compromise(self.mem[(self.mem[self.mem[(self.cur_pen + FOURTH_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int(), -self.mem[(self.mem[self.mem[(self.cur_pen + EIGHTH_OCTANT) as usize].rh() as usize].lh() + 1) as usize].int());
}
_ => {
}
}
} else {
if self.mem[q as usize].b1() <= SWITCH_X_AND_Y {
pen_edge = self.mem[(self.mem[self.mem[(self.cur_pen + self.mem[q as usize].b1()) as usize].rh() as usize].lh() + 1) as usize].int();
} else {
pen_edge = -self.mem[(self.mem[self.mem[(self.cur_pen + self.mem[q as usize].b1()) as usize].rh() as usize].lh() + 1) as usize].int();
}
}
}
if (self.mem[q as usize].b1() & 1 != 0) {
a = self.good_val(b, pen_edge + (self.cur_gran / 2));
} else {
a = self.good_val(b - 1, pen_edge + (self.cur_gran / 2));
}
} else {
a = b;
}
} else {
a = b;
}
self.before_and_after(b, a, q);
}
p = q;
if p == self.cur_spec { break; } }
if self.cur_rounding_ptr > 0 {
p = self.node_to_round[0];
first_x = self.mem[(p + 1) as usize].int();
first_y = self.mem[(p + 2) as usize].int();
let t1 = self.cur_rounding_ptr as usize;
let t2 = self.before[0];
self.before[t1] = t2;
let t3 = self.cur_rounding_ptr as usize;
let t4 = self.node_to_round[0];
self.node_to_round[t3] = t4;
loop {
let t5 = self.cur_rounding_ptr as usize;
let t6 = self.after[0];
self.after[t5] = t6;
all_safe = true;
next_a = self.after[0];
for t7 in 0..=self.cur_rounding_ptr - 1 { k = t7;
a = next_a;
b = self.before[k as usize];
next_a = self.after[(k + 1) as usize];
aa = next_a;
bb = self.before[(k + 1) as usize];
if (a != b) || (aa != bb) {
p = self.node_to_round[k as usize];
pp = self.node_to_round[(k + 1) as usize];
if aa == bb {
if pp == self.node_to_round[0] {
self.unskew(first_x, first_y, self.mem[pp as usize].b1());
} else {
self.unskew(self.mem[(pp + 1) as usize].int(), self.mem[(pp + 2) as usize].int(), self.mem[pp as usize].b1());
}
self.skew(self.cur_x, self.cur_y, self.mem[p as usize].b1());
bb = self.cur_x;
aa = bb;
dd = self.cur_y;
cc = dd;
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
b = -b;
a = -a;
}
} else {
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
bb = -bb;
aa = -aa;
b = -b;
a = -a;
}
if pp == self.node_to_round[0] {
dd = first_y - bb;
} else {
dd = self.mem[(pp + 2) as usize].int() - bb;
}
if ((aa - bb) & 1 != 0) {
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
cc = dd - (((aa - bb) + 1) / 2);
} else {
cc = dd - (((aa - bb) - 1) / 2);
}
} else {
cc = dd - ((aa - bb) / 2);
}
}
d = self.mem[(p + 2) as usize].int();
if ((a - b) & 1 != 0) {
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
c = d - (((a - b) - 1) / 2);
} else {
c = d - (((a - b) + 1) / 2);
}
} else {
c = d - ((a - b) / 2);
}
if (((aa < a) || (cc < c)) || ((aa - a) > (2 * (bb - b)))) || ((cc - c) > (2 * (dd - d))) {
all_safe = false;
let t8 = k as usize;
let t9 = self.before[k as usize];
self.after[t8] = t9;
if k == (self.cur_rounding_ptr - 1) {
let t10 = 0;
let t11 = self.before[0];
self.after[t10] = t11;
} else {
let t12 = (k + 1) as usize;
let t13 = self.before[(k + 1) as usize];
self.after[t12] = t13;
}
}
}
}
if all_safe { break; } }
for t14 in 0..=self.cur_rounding_ptr - 1 { k = t14;
a = self.after[k as usize];
b = self.before[k as usize];
aa = self.after[(k + 1) as usize];
bb = self.before[(k + 1) as usize];
if (a != b) || (aa != bb) {
p = self.node_to_round[k as usize];
pp = self.node_to_round[(k + 1) as usize];
if aa == bb {
if pp == self.node_to_round[0] {
self.unskew(first_x, first_y, self.mem[pp as usize].b1());
} else {
self.unskew(self.mem[(pp + 1) as usize].int(), self.mem[(pp + 2) as usize].int(), self.mem[pp as usize].b1());
}
self.skew(self.cur_x, self.cur_y, self.mem[p as usize].b1());
bb = self.cur_x;
aa = bb;
dd = self.cur_y;
cc = dd;
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
b = -b;
a = -a;
}
} else {
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
bb = -bb;
aa = -aa;
b = -b;
a = -a;
}
if pp == self.node_to_round[0] {
dd = first_y - bb;
} else {
dd = self.mem[(pp + 2) as usize].int() - bb;
}
if ((aa - bb) & 1 != 0) {
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
cc = dd - (((aa - bb) + 1) / 2);
} else {
cc = dd - (((aa - bb) - 1) / 2);
}
} else {
cc = dd - ((aa - bb) / 2);
}
}
d = self.mem[(p + 2) as usize].int();
if ((a - b) & 1 != 0) {
if self.mem[p as usize].b1() > SWITCH_X_AND_Y {
c = d - (((a - b) - 1) / 2);
} else {
c = d - (((a - b) + 1) / 2);
}
} else {
c = d - ((a - b) / 2);
}
if b == bb {
alpha = 268435456;
} else {
alpha = self.make_fraction(aa - a, bb - b);
}
if d == dd {
beta = 268435456;
} else {
beta = self.make_fraction(cc - c, dd - d);
}
loop {
let t15 = self.take_fraction(alpha, self.mem[(p + 1) as usize].int() - b) + a;
let t16 = (p + 1) as usize;
self.mem[t16].set_int(t15);
let t17 = self.take_fraction(beta, self.mem[(p + 2) as usize].int() - d) + c;
let t18 = (p + 2) as usize;
self.mem[t18].set_int(t17);
let t19 = self.take_fraction(alpha, self.mem[(p + 5) as usize].int() - b) + a;
let t20 = (p + 5) as usize;
self.mem[t20].set_int(t19);
let t21 = self.take_fraction(beta, self.mem[(p + 6) as usize].int() - d) + c;
let t22 = (p + 6) as usize;
self.mem[t22].set_int(t21);
p = self.mem[p as usize].rh();
let t23 = self.take_fraction(alpha, self.mem[(p + 3) as usize].int() - b) + a;
let t24 = (p + 3) as usize;
self.mem[t24].set_int(t23);
let t25 = self.take_fraction(beta, self.mem[(p + 4) as usize].int() - d) + c;
let t26 = (p + 4) as usize;
self.mem[t26].set_int(t25);
if p == pp { break; } }
}
}
}
}

pub fn new_boundary(&mut self, mut p: i32, mut octant: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = self.mem[p as usize].rh();
r = self.get_node(KNOT_NODE_SIZE);
self.mem[r as usize].set_rh(q);
self.mem[p as usize].set_rh(r);
let t3 = r as usize;
let t4 = self.mem[q as usize].b0();
self.mem[t3].set_b0(t4);
let t5 = (r + 3) as usize;
let t6 = self.mem[(q + 3) as usize].int();
self.mem[t5].set_int(t6);
let t7 = (r + 4) as usize;
let t8 = self.mem[(q + 4) as usize].int();
self.mem[t7].set_int(t8);
self.mem[r as usize].set_b1(ENDPOINT);
self.mem[q as usize].set_b0(ENDPOINT);
let t11 = (r + 5) as usize;
self.mem[t11].set_int(octant);
let t12 = (q + 3) as usize;
let t13 = self.mem[q as usize].b1();
self.mem[t12].set_int(t13);
self.unskew(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int(), self.mem[q as usize].b1());
self.skew(self.cur_x, self.cur_y, octant);
let t14 = (r + 1) as usize;
let t15 = self.cur_x;
self.mem[t14].set_int(t15);
let t16 = (r + 2) as usize;
let t17 = self.cur_y;
self.mem[t16].set_int(t17);
}

pub fn make_spec(&mut self, mut h: i32, mut safety_margin: i32, mut tracing: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut k: i32 = Default::default();
let mut chopped: i32 = Default::default();
let mut o1: i32 = Default::default();
let mut o2: i32 = Default::default();
let mut clockwise: bool = Default::default();
let mut dx1: i32 = Default::default();
let mut dy1: i32 = Default::default();
let mut dx2: i32 = Default::default();
let mut dy2: i32 = Default::default();
let mut dmax: i32 = Default::default();
let mut del: i32 = Default::default();
self.cur_spec = h;
if tracing > 0 {
self.print_path(self.cur_spec, 559, true);
}
self.max_allowed = ((268435456 - 32768) - 1) - safety_margin;
p = self.cur_spec;
k = 1;
chopped = 0;
dmax = self.max_allowed / 2;
loop {
if self.mem[(p + 3) as usize].int().abs() >= dmax {
if self.mem[(p + 3) as usize].int().abs() > self.max_allowed {
chopped = 1;
if self.mem[(p + 3) as usize].int() > 0 {
let t1 = (p + 3) as usize;
let t2 = self.max_allowed;
self.mem[t1].set_int(t2);
} else {
let t3 = (p + 3) as usize;
let t4 = -self.max_allowed;
self.mem[t3].set_int(t4);
}
} else {
if chopped == 0 {
chopped = -1;
}
}
}
if self.mem[(p + 4) as usize].int().abs() >= dmax {
if self.mem[(p + 4) as usize].int().abs() > self.max_allowed {
chopped = 1;
if self.mem[(p + 4) as usize].int() > 0 {
let t5 = (p + 4) as usize;
let t6 = self.max_allowed;
self.mem[t5].set_int(t6);
} else {
let t7 = (p + 4) as usize;
let t8 = -self.max_allowed;
self.mem[t7].set_int(t8);
}
} else {
if chopped == 0 {
chopped = -1;
}
}
}
if self.mem[(p + 1) as usize].int().abs() >= dmax {
if self.mem[(p + 1) as usize].int().abs() > self.max_allowed {
chopped = 1;
if self.mem[(p + 1) as usize].int() > 0 {
let t9 = (p + 1) as usize;
let t10 = self.max_allowed;
self.mem[t9].set_int(t10);
} else {
let t11 = (p + 1) as usize;
let t12 = -self.max_allowed;
self.mem[t11].set_int(t12);
}
} else {
if chopped == 0 {
chopped = -1;
}
}
}
if self.mem[(p + 2) as usize].int().abs() >= dmax {
if self.mem[(p + 2) as usize].int().abs() > self.max_allowed {
chopped = 1;
if self.mem[(p + 2) as usize].int() > 0 {
let t13 = (p + 2) as usize;
let t14 = self.max_allowed;
self.mem[t13].set_int(t14);
} else {
let t15 = (p + 2) as usize;
let t16 = -self.max_allowed;
self.mem[t15].set_int(t16);
}
} else {
if chopped == 0 {
chopped = -1;
}
}
}
if self.mem[(p + 5) as usize].int().abs() >= dmax {
if self.mem[(p + 5) as usize].int().abs() > self.max_allowed {
chopped = 1;
if self.mem[(p + 5) as usize].int() > 0 {
let t17 = (p + 5) as usize;
let t18 = self.max_allowed;
self.mem[t17].set_int(t18);
} else {
let t19 = (p + 5) as usize;
let t20 = -self.max_allowed;
self.mem[t19].set_int(t20);
}
} else {
if chopped == 0 {
chopped = -1;
}
}
}
if self.mem[(p + 6) as usize].int().abs() >= dmax {
if self.mem[(p + 6) as usize].int().abs() > self.max_allowed {
chopped = 1;
if self.mem[(p + 6) as usize].int() > 0 {
let t21 = (p + 6) as usize;
let t22 = self.max_allowed;
self.mem[t21].set_int(t22);
} else {
let t23 = (p + 6) as usize;
let t24 = -self.max_allowed;
self.mem[t23].set_int(t24);
}
} else {
if chopped == 0 {
chopped = -1;
}
}
}
p = self.mem[p as usize].rh();
self.mem[p as usize].set_b0(k);
if k < MAX_QUARTERWORD {
k = k + 1;
} else {
k = 1;
}
if p == self.cur_spec { break; } }
if chopped > 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(563);
self.help_ptr = 4;
self.help_line[3] = 564;
self.help_line[2] = 565;
self.help_line[1] = 566;
self.help_line[0] = 567;
self.put_get_error();
}
self.quadrant_subdivide();
if (self.internal[(AUTOROUNDING - 1) as usize] > 0) && (chopped == 0) {
self.xy_round();
}
self.octant_subdivide();
if (self.internal[(AUTOROUNDING - 1) as usize] > 65536) && (chopped == 0) {
self.diag_round();
}
p = self.cur_spec;
loop {
'continue_again30: loop {
q = self.mem[p as usize].rh();
if p != q {
if self.mem[(p + 1) as usize].int() == self.mem[(p + 5) as usize].int() {
if self.mem[(p + 2) as usize].int() == self.mem[(p + 6) as usize].int() {
if self.mem[(p + 1) as usize].int() == self.mem[(q + 3) as usize].int() {
if self.mem[(p + 2) as usize].int() == self.mem[(q + 4) as usize].int() {
self.unskew(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int(), self.mem[q as usize].b1());
self.skew(self.cur_x, self.cur_y, self.mem[p as usize].b1());
if self.mem[(p + 1) as usize].int() == self.cur_x {
if self.mem[(p + 2) as usize].int() == self.cur_y {
self.remove_cubic(p);
if q != self.cur_spec {
continue 'continue_again30;
}
self.cur_spec = p;
q = p;
}
}
}
}
}
}
}
break; }
p = q;
if p == self.cur_spec { break; } }
self.turning_number = 0;
p = self.cur_spec;
q = self.mem[p as usize].rh();
loop {
r = self.mem[q as usize].rh();
if (self.mem[p as usize].b1() != self.mem[q as usize].b1()) || (q == r) {
self.new_boundary(p, self.mem[p as usize].b1());
s = self.mem[p as usize].rh();
o1 = self.octant_number[(self.mem[p as usize].b1() - FIRST_OCTANT) as usize];
o2 = self.octant_number[(self.mem[q as usize].b1() - FIRST_OCTANT) as usize];
'done_on31: {
match o2 - o1 {
1 | -7 | 7 | -1 => { // 1, ('num', 7), 7, ('num', 1)
break 'done_on31;
}
2 | -6 => { // 2, ('num', 6)
clockwise = false;
}
3 | -5 | 4 | -4 | 5 | -3 => { // 3, ('num', 5), 4, ('num', 4), 5, ('num', 3)
dx1 = self.mem[(s + 1) as usize].int() - self.mem[(s + 3) as usize].int();
dy1 = self.mem[(s + 2) as usize].int() - self.mem[(s + 4) as usize].int();
if dx1 == 0 {
if dy1 == 0 {
dx1 = self.mem[(s + 1) as usize].int() - self.mem[(p + 5) as usize].int();
dy1 = self.mem[(s + 2) as usize].int() - self.mem[(p + 6) as usize].int();
if dx1 == 0 {
if dy1 == 0 {
dx1 = self.mem[(s + 1) as usize].int() - self.mem[(p + 1) as usize].int();
dy1 = self.mem[(s + 2) as usize].int() - self.mem[(p + 2) as usize].int();
}
}
}
}
dmax = dx1.abs();
if dy1.abs() > dmax {
dmax = dy1.abs();
}
while dmax < 268435456 {
dmax = dmax + dmax;
dx1 = dx1 + dx1;
dy1 = dy1 + dy1;
}
dx2 = self.mem[(q + 5) as usize].int() - self.mem[(q + 1) as usize].int();
dy2 = self.mem[(q + 6) as usize].int() - self.mem[(q + 2) as usize].int();
if dx2 == 0 {
if dy2 == 0 {
dx2 = self.mem[(r + 3) as usize].int() - self.mem[(q + 1) as usize].int();
dy2 = self.mem[(r + 4) as usize].int() - self.mem[(q + 2) as usize].int();
if dx2 == 0 {
if dy2 == 0 {
if self.mem[r as usize].b1() == ENDPOINT {
self.cur_x = self.mem[(r + 1) as usize].int();
self.cur_y = self.mem[(r + 2) as usize].int();
} else {
self.unskew(self.mem[(r + 1) as usize].int(), self.mem[(r + 2) as usize].int(), self.mem[r as usize].b1());
self.skew(self.cur_x, self.cur_y, self.mem[q as usize].b1());
}
dx2 = self.cur_x - self.mem[(q + 1) as usize].int();
dy2 = self.cur_y - self.mem[(q + 2) as usize].int();
}
}
}
}
dmax = dx2.abs();
if dy2.abs() > dmax {
dmax = dy2.abs();
}
while dmax < 268435456 {
dmax = dmax + dmax;
dx2 = dx2 + dx2;
dy2 = dy2 + dy2;
}
self.unskew(dx1, dy1, self.mem[p as usize].b1());
del = self.pyth_add(self.cur_x, self.cur_y);
dx1 = self.make_fraction(self.cur_x, del);
dy1 = self.make_fraction(self.cur_y, del);
self.unskew(dx2, dy2, self.mem[q as usize].b1());
del = self.pyth_add(self.cur_x, self.cur_y);
dx2 = self.make_fraction(self.cur_x, del);
dy2 = self.make_fraction(self.cur_y, del);
del = self.take_fraction(dx1, dy2) - self.take_fraction(dx2, dy1);
if del > 4684844 {
clockwise = false;
} else {
if del < (-4684844) {
clockwise = true;
} else {
clockwise = self.rev_turns;
}
}
}
6 | -2 => { // 6, ('num', 2)
clockwise = true;
}
0 => { // 0
clockwise = self.rev_turns;
}
_ => {
}
}
loop {
if clockwise {
if o1 == 1 {
o1 = 8;
} else {
o1 = o1 - 1;
}
} else {
if o1 == 8 {
o1 = 1;
} else {
o1 = o1 + 1;
}
}
if o1 == o2 {
break 'done_on31;
}
self.new_boundary(s, self.octant_code[(o1 - 1) as usize]);
s = self.mem[s as usize].rh();
let t32 = (s + 3) as usize;
let t33 = self.mem[(s + 5) as usize].int();
self.mem[t32].set_int(t33);
}
}
if q == r {
q = self.mem[q as usize].rh();
r = q;
p = s;
self.mem[s as usize].set_rh(q);
let t35 = (q + 3) as usize;
let t36 = self.mem[(q + 5) as usize].int();
self.mem[t35].set_int(t36);
self.mem[q as usize].set_b0(ENDPOINT);
self.free_node(self.cur_spec, KNOT_NODE_SIZE);
self.cur_spec = q;
}
p = self.mem[p as usize].rh();
loop {
s = self.mem[p as usize].rh();
o1 = self.octant_number[(self.mem[(p + 5) as usize].int() - FIRST_OCTANT) as usize];
o2 = self.octant_number[(self.mem[(s + 3) as usize].int() - FIRST_OCTANT) as usize];
if (o1 - o2).abs() == 1 {
if o2 < o1 {
o2 = o1;
}
if (o2 & 1 != 0) {
self.mem[(p + 6) as usize].set_int(AXIS);
} else {
self.mem[(p + 6) as usize].set_int(DIAGONAL);
}
} else {
if o1 == 8 {
self.turning_number = self.turning_number + 1;
} else {
self.turning_number = self.turning_number - 1;
}
self.mem[(p + 6) as usize].set_int(AXIS);
}
let t41 = (s + 4) as usize;
let t42 = self.mem[(p + 6) as usize].int();
self.mem[t41].set_int(t42);
p = s;
if p == q { break; } }
}
p = q;
q = r;
if p == self.cur_spec { break; } }
while self.mem[self.cur_spec as usize].b0() != ENDPOINT {
self.cur_spec = self.mem[self.cur_spec as usize].rh();
}
if tracing > 0 {
if (self.internal[(AUTOROUNDING - 1) as usize] <= 0) || (chopped != 0) {
self.print_spec(560);
} else {
if self.internal[(AUTOROUNDING - 1) as usize] > 65536 {
self.print_spec(561);
} else {
self.print_spec(562);
}
}
}
result = self.cur_spec;
result }

pub fn end_round(&mut self, mut x: i32, mut y: i32) {
y = (y + 32768) - self.y_corr[(self.octant - FIRST_OCTANT) as usize];
x = (x + y) - self.x_corr[(self.octant - FIRST_OCTANT) as usize];
self.m1 = self.floor_unscaled(x);
self.n1 = self.floor_unscaled(y);
if (x - (65536 * self.m1)) >= ((y - (65536 * self.n1)) + self.z_corr[(self.octant - FIRST_OCTANT) as usize]) {
self.d1 = 1;
} else {
self.d1 = 0;
}
}

pub fn fill_spec(&mut self, mut h: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.begin_edge_tracing();
}
p = h;
loop {
self.octant = self.mem[(p + 3) as usize].int();
q = p;
while self.mem[q as usize].b1() != ENDPOINT {
q = self.mem[q as usize].rh();
}
if q != p {
self.end_round(self.mem[(p + 1) as usize].int(), self.mem[(p + 2) as usize].int());
self.m0 = self.m1;
self.n0 = self.n1;
self.d0 = self.d1;
self.end_round(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int());
if (self.n1 - self.n0) >= MOVE_SIZE {
self.overflow(540, MOVE_SIZE);
}
let t1 = 0;
let t2 = self.d0;
self.move_[t1] = t2;
self.move_ptr = 0;
r = p;
loop {
s = self.mem[r as usize].rh();
self.make_moves(self.mem[(r + 1) as usize].int(), self.mem[(r + 5) as usize].int(), self.mem[(s + 3) as usize].int(), self.mem[(s + 1) as usize].int(), self.mem[(r + 2) as usize].int() + 32768, self.mem[(r + 6) as usize].int() + 32768, self.mem[(s + 4) as usize].int() + 32768, self.mem[(s + 2) as usize].int() + 32768, self.xy_corr[(self.octant - FIRST_OCTANT) as usize], self.y_corr[(self.octant - FIRST_OCTANT) as usize]);
r = s;
if r == q { break; } }
let t3 = self.move_ptr as usize;
let t4 = self.move_[self.move_ptr as usize] - self.d1;
self.move_[t3] = t4;
if self.internal[(SMOOTHING - 1) as usize] > 0 {
self.smooth_moves(0, self.move_ptr);
}
self.move_to_edges(self.m0, self.n0, self.m1, self.n1);
}
p = self.mem[q as usize].rh();
if p == h { break; } }
self.toss_knot_list(h);
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.end_edge_tracing();
}
}

pub fn dup_offset(&mut self, mut w: i32) {
let mut r: i32 = Default::default();
r = self.get_node(COORD_NODE_SIZE);
let t1 = (r + 1) as usize;
let t2 = self.mem[(w + 1) as usize].int();
self.mem[t1].set_int(t2);
let t3 = (r + 2) as usize;
let t4 = self.mem[(w + 2) as usize].int();
self.mem[t3].set_int(t4);
let t5 = r as usize;
let t6 = self.mem[w as usize].rh();
self.mem[t5].set_rh(t6);
let t7 = self.mem[w as usize].rh() as usize;
self.mem[t7].set_lh(r);
self.mem[r as usize].set_lh(w);
self.mem[w as usize].set_rh(r);
}

pub fn make_pen(&mut self, mut h: i32) -> i32 {
let mut result: i32 = Default::default();
let mut o: i32 = Default::default();
let mut oo: i32 = Default::default();
let mut k: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut w: i32 = Default::default();
let mut hh: i32 = Default::default();
let mut n: i32 = Default::default();
let mut dx: i32 = Default::default();
let mut dy: i32 = Default::default();
let mut mc: i32 = Default::default();
q = h;
r = self.mem[q as usize].rh();
mc = self.mem[(h + 1) as usize].int().abs();
'found_on1: {
'not_found_on1: {
if q == r {
hh = h;
self.mem[h as usize].set_b1(0);
if mc < self.mem[(h + 2) as usize].int().abs() {
mc = self.mem[(h + 2) as usize].int().abs();
}
} else {
o = 0;
hh = MEM_MIN;
'done_on3: {
loop {
s = self.mem[r as usize].rh();
if mc < self.mem[(r + 1) as usize].int().abs() {
mc = self.mem[(r + 1) as usize].int().abs();
}
if mc < self.mem[(r + 2) as usize].int().abs() {
mc = self.mem[(r + 2) as usize].int().abs();
}
dx = self.mem[(r + 1) as usize].int() - self.mem[(q + 1) as usize].int();
dy = self.mem[(r + 2) as usize].int() - self.mem[(q + 2) as usize].int();
if dx == 0 {
if dy == 0 {
break 'not_found_on1;
}
}
if self.ab_vs_cd(dx, self.mem[(s + 2) as usize].int() - self.mem[(r + 2) as usize].int(), dy, self.mem[(s + 1) as usize].int() - self.mem[(r + 1) as usize].int()) < 0 {
break 'not_found_on1;
}
if dx > 0 {
self.octant = FIRST_OCTANT;
} else {
if dx == 0 {
if dy > 0 {
self.octant = FIRST_OCTANT;
} else {
self.octant = FIRST_OCTANT + NEGATE_X;
}
} else {
dx = -dx;
self.octant = FIRST_OCTANT + NEGATE_X;
}
}
if dy < 0 {
dy = -dy;
self.octant = self.octant + NEGATE_Y;
} else {
if dy == 0 {
if self.octant > FIRST_OCTANT {
self.octant = (FIRST_OCTANT + NEGATE_X) + NEGATE_Y;
}
}
}
if dx < dy {
self.octant = self.octant + SWITCH_X_AND_Y;
}
let t4 = q as usize;
let t5 = self.octant;
self.mem[t4].set_b1(t5);
oo = self.octant_number[(self.octant - FIRST_OCTANT) as usize];
if o > oo {
if hh != MEM_MIN {
break 'not_found_on1;
}
hh = q;
}
o = oo;
if (q == h) && (hh != MEM_MIN) {
break 'done_on3;
}
q = r;
r = s;
}
}
}
if mc >= (268435456 - 32768) {
break 'not_found_on1;
}
p = self.get_node(PEN_NODE_SIZE);
q = hh;
self.mem[(p + 9) as usize].set_int(mc);
self.mem[p as usize].set_lh(MEM_MIN);
if self.mem[q as usize].rh() != q {
self.mem[p as usize].set_rh(MEM_MIN + 1);
}
for t9 in 1..=8 { k = t9;
self.octant = self.octant_code[(k - 1) as usize];
n = 0;
h = p + self.octant;
'done1_on10: {
loop {
r = self.get_node(COORD_NODE_SIZE);
self.skew(self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int(), self.octant);
let t11 = (r + 1) as usize;
let t12 = self.cur_x;
self.mem[t11].set_int(t12);
let t13 = (r + 2) as usize;
let t14 = self.cur_y;
self.mem[t13].set_int(t14);
if n == 0 {
self.mem[h as usize].set_rh(r);
} else {
if (k & 1 != 0) {
self.mem[w as usize].set_rh(r);
self.mem[r as usize].set_lh(w);
} else {
self.mem[w as usize].set_lh(r);
self.mem[r as usize].set_rh(w);
}
}
w = r;
if self.mem[q as usize].b1() != self.octant {
break 'done1_on10;
}
q = self.mem[q as usize].rh();
n = n + 1;
}
}
r = self.mem[h as usize].rh();
if (k & 1 != 0) {
self.mem[w as usize].set_rh(r);
self.mem[r as usize].set_lh(w);
} else {
self.mem[w as usize].set_lh(r);
self.mem[r as usize].set_rh(w);
self.mem[h as usize].set_rh(w);
r = w;
}
if (self.mem[(r + 2) as usize].int() != self.mem[(self.mem[r as usize].rh() + 2) as usize].int()) || (n == 0) {
self.dup_offset(r);
n = n + 1;
}
r = self.mem[r as usize].lh();
if self.mem[(r + 1) as usize].int() != self.mem[(self.mem[r as usize].lh() + 1) as usize].int() {
self.dup_offset(r);
} else {
n = n - 1;
}
if n >= MAX_QUARTERWORD {
self.overflow(579, MAX_QUARTERWORD);
}
self.mem[h as usize].set_lh(n);
}
break 'found_on1;
}
p = MEM_MIN + 3;
if mc >= (268435456 - 32768) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(573);
self.help_ptr = 2;
self.help_line[1] = 574;
self.help_line[0] = 575;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(576);
self.help_ptr = 3;
self.help_line[2] = 577;
self.help_line[1] = 578;
self.help_line[0] = 575;
}
self.put_get_error();
}
if self.internal[(TRACING_PENS - 1) as usize] > 0 {
self.print_pen(p, 572, true);
}
result = p;
result }

pub fn trivial_knot(&mut self, mut x: i32, mut y: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.get_node(KNOT_NODE_SIZE);
self.mem[p as usize].set_b0(EXPLICIT);
self.mem[p as usize].set_b1(EXPLICIT);
self.mem[(p + 1) as usize].set_int(x);
self.mem[(p + 3) as usize].set_int(x);
self.mem[(p + 5) as usize].set_int(x);
self.mem[(p + 2) as usize].set_int(y);
self.mem[(p + 4) as usize].set_int(y);
self.mem[(p + 6) as usize].set_int(y);
result = p;
result }

pub fn make_path(&mut self, mut pen_head: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut k: i32 = Default::default();
let mut h: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
p = 3000000 - 1;
for t1 in 1..=8 { k = t1;
self.octant = self.octant_code[(k - 1) as usize];
h = pen_head + self.octant;
n = self.mem[h as usize].lh();
w = self.mem[h as usize].rh();
if !(k & 1 != 0) {
w = self.mem[w as usize].lh();
}
for t2 in 1..=n + 1 { m = t2;
if (k & 1 != 0) {
ww = self.mem[w as usize].rh();
} else {
ww = self.mem[w as usize].lh();
}
if (self.mem[(ww + 1) as usize].int() != self.mem[(w + 1) as usize].int()) || (self.mem[(ww + 2) as usize].int() != self.mem[(w + 2) as usize].int()) {
self.unskew(self.mem[(ww + 1) as usize].int(), self.mem[(ww + 2) as usize].int(), self.octant);
let t3 = self.trivial_knot(self.cur_x, self.cur_y);
let t4 = p as usize;
self.mem[t4].set_rh(t3);
p = self.mem[p as usize].rh();
}
w = ww;
}
}
if p == (3000000 - 1) {
w = self.mem[(pen_head + FIRST_OCTANT) as usize].rh();
p = self.trivial_knot(self.mem[(w + 1) as usize].int() + self.mem[(w + 2) as usize].int(), self.mem[(w + 2) as usize].int());
self.mem[(3000000 - 1) as usize].set_rh(p);
}
let t6 = p as usize;
let t7 = self.mem[(3000000 - 1) as usize].rh();
self.mem[t6].set_rh(t7);
result = self.mem[(3000000 - 1) as usize].rh();
result }

pub fn find_offset(&mut self, mut x: i32, mut y: i32, mut p: i32) {
let mut octant: i32 = Default::default();
let mut s: i32 = Default::default();
let mut n: i32 = Default::default();
let mut h: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
'exit_on1: {
if x > 0 {
octant = FIRST_OCTANT;
} else {
if x == 0 {
if y <= 0 {
if y == 0 {
self.cur_x = 0;
self.cur_y = 0;
break 'exit_on1;
} else {
octant = FIRST_OCTANT + NEGATE_X;
}
} else {
octant = FIRST_OCTANT;
}
} else {
x = -x;
if y == 0 {
octant = (FIRST_OCTANT + NEGATE_X) + NEGATE_Y;
} else {
octant = FIRST_OCTANT + NEGATE_X;
}
}
}
if y < 0 {
octant = octant + NEGATE_Y;
y = -y;
}
if x >= y {
x = x - y;
} else {
octant = octant + SWITCH_X_AND_Y;
x = y - x;
y = y - x;
}
if (self.octant_number[(octant - FIRST_OCTANT) as usize] & 1 != 0) {
s = -1;
} else {
s = 1;
}
h = p + octant;
w = self.mem[self.mem[h as usize].rh() as usize].rh();
ww = self.mem[w as usize].rh();
n = self.mem[h as usize].lh();
'done_on1: {
while n > 1 {
if self.ab_vs_cd(x, self.mem[(ww + 2) as usize].int() - self.mem[(w + 2) as usize].int(), y, self.mem[(ww + 1) as usize].int() - self.mem[(w + 1) as usize].int()) != s {
break 'done_on1;
}
w = ww;
ww = self.mem[w as usize].rh();
n = n - 1;
}
}
self.unskew(self.mem[(w + 1) as usize].int(), self.mem[(w + 2) as usize].int(), octant);
}
}

pub fn split_for_offset(&mut self, mut p: i32, mut t: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = self.mem[p as usize].rh();
self.split_cubic(p, t, self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int());
r = self.mem[p as usize].rh();
if self.mem[(r + 2) as usize].int() < self.mem[(p + 2) as usize].int() {
let t1 = (r + 2) as usize;
let t2 = self.mem[(p + 2) as usize].int();
self.mem[t1].set_int(t2);
} else {
if self.mem[(r + 2) as usize].int() > self.mem[(q + 2) as usize].int() {
let t3 = (r + 2) as usize;
let t4 = self.mem[(q + 2) as usize].int();
self.mem[t3].set_int(t4);
}
}
if self.mem[(r + 1) as usize].int() < self.mem[(p + 1) as usize].int() {
let t5 = (r + 1) as usize;
let t6 = self.mem[(p + 1) as usize].int();
self.mem[t5].set_int(t6);
} else {
if self.mem[(r + 1) as usize].int() > self.mem[(q + 1) as usize].int() {
let t7 = (r + 1) as usize;
let t8 = self.mem[(q + 1) as usize].int();
self.mem[t7].set_int(t8);
}
}
}

pub fn fin_offset_prep(&mut self, mut p: i32, mut k: i32, mut w: i32, mut x0: i32, mut x1: i32, mut x2: i32, mut y0: i32, mut y1: i32, mut y2: i32, mut rising: bool, mut n: i32) {
let mut ww: i32 = Default::default();
let mut du: i32 = Default::default();
let mut dv: i32 = Default::default();
let mut t0: i32 = Default::default();
let mut t1: i32 = Default::default();
let mut t2: i32 = Default::default();
let mut t: i32 = Default::default();
let mut s: i32 = Default::default();
let mut v: i32 = Default::default();
'exit_on1: {
loop {
self.mem[p as usize].set_b1(k);
if rising {
if k == n {
break 'exit_on1;
} else {
ww = self.mem[w as usize].rh();
}
} else {
if k == 1 {
break 'exit_on1;
} else {
ww = self.mem[w as usize].lh();
}
}
du = self.mem[(ww + 1) as usize].int() - self.mem[(w + 1) as usize].int();
dv = self.mem[(ww + 2) as usize].int() - self.mem[(w + 2) as usize].int();
if du.abs() >= dv.abs() {
s = self.make_fraction(dv, du);
t0 = self.take_fraction(x0, s) - y0;
t1 = self.take_fraction(x1, s) - y1;
t2 = self.take_fraction(x2, s) - y2;
} else {
s = self.make_fraction(du, dv);
t0 = x0 - self.take_fraction(y0, s);
t1 = x1 - self.take_fraction(y1, s);
t2 = x2 - self.take_fraction(y2, s);
}
t = self.crossing_point(t0, t1, t2);
if t >= 268435456 {
break 'exit_on1;
}
self.split_for_offset(p, t);
self.mem[p as usize].set_b1(k);
p = self.mem[p as usize].rh();
v = x0 - self.take_fraction(x0 - x1, t);
x1 = x1 - self.take_fraction(x1 - x2, t);
x0 = v - self.take_fraction(v - x1, t);
v = y0 - self.take_fraction(y0 - y1, t);
y1 = y1 - self.take_fraction(y1 - y2, t);
y0 = v - self.take_fraction(v - y1, t);
t1 = t1 - self.take_fraction(t1 - t2, t);
if t1 > 0 {
t1 = 0;
}
t = self.crossing_point(0, -t1, -t2);
if t < 268435456 {
self.split_for_offset(p, t);
let t4 = self.mem[p as usize].rh() as usize;
self.mem[t4].set_b1(k);
v = x1 - self.take_fraction(x1 - x2, t);
x1 = x0 - self.take_fraction(x0 - x1, t);
x2 = x1 - self.take_fraction(x1 - v, t);
v = y1 - self.take_fraction(y1 - y2, t);
y1 = y0 - self.take_fraction(y0 - y1, t);
y2 = y1 - self.take_fraction(y1 - v, t);
}
if rising {
k = k + 1;
} else {
k = k - 1;
}
w = ww;
}
}
}

pub fn offset_prep(&mut self, mut c: i32, mut h: i32) {
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut lh: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut k: i32 = Default::default();
let mut w: i32 = Default::default();
let mut x0: i32 = Default::default();
let mut x1: i32 = Default::default();
let mut x2: i32 = Default::default();
let mut y0: i32 = Default::default();
let mut y1: i32 = Default::default();
let mut y2: i32 = Default::default();
let mut t0: i32 = Default::default();
let mut t1: i32 = Default::default();
let mut t2: i32 = Default::default();
let mut du: i32 = Default::default();
let mut dv: i32 = Default::default();
let mut dx: i32 = Default::default();
let mut dy: i32 = Default::default();
let mut max_coef: i32 = Default::default();
let mut x0a: i32 = Default::default();
let mut x1a: i32 = Default::default();
let mut x2a: i32 = Default::default();
let mut y0a: i32 = Default::default();
let mut y1a: i32 = Default::default();
let mut y2a: i32 = Default::default();
let mut t: i32 = Default::default();
let mut s: i32 = Default::default();
p = c;
n = self.mem[h as usize].lh();
lh = self.mem[h as usize].rh();
while self.mem[p as usize].b1() != ENDPOINT {
q = self.mem[p as usize].rh();
if n <= 1 {
self.mem[p as usize].set_b1(1);
} else {
x0 = self.mem[(p + 5) as usize].int() - self.mem[(p + 1) as usize].int();
x2 = self.mem[(q + 1) as usize].int() - self.mem[(q + 3) as usize].int();
x1 = self.mem[(q + 3) as usize].int() - self.mem[(p + 5) as usize].int();
y0 = self.mem[(p + 6) as usize].int() - self.mem[(p + 2) as usize].int();
y2 = self.mem[(q + 2) as usize].int() - self.mem[(q + 4) as usize].int();
y1 = self.mem[(q + 4) as usize].int() - self.mem[(p + 6) as usize].int();
max_coef = x0.abs();
if x1.abs() > max_coef {
max_coef = x1.abs();
}
if x2.abs() > max_coef {
max_coef = x2.abs();
}
if y0.abs() > max_coef {
max_coef = y0.abs();
}
if y1.abs() > max_coef {
max_coef = y1.abs();
}
if y2.abs() > max_coef {
max_coef = y2.abs();
}
'not_found_on2: {
if max_coef == 0 {
break 'not_found_on2;
}
while max_coef < 134217728 {
max_coef = max_coef + max_coef;
x0 = x0 + x0;
x1 = x1 + x1;
x2 = x2 + x2;
y0 = y0 + y0;
y1 = y1 + y1;
y2 = y2 + y2;
}
dx = x0;
dy = y0;
if dx == 0 {
if dy == 0 {
dx = x1;
dy = y1;
if dx == 0 {
if dy == 0 {
dx = x2;
dy = y2;
}
}
}
}
if dx == 0 {
self.fin_offset_prep(p, n, self.mem[self.mem[lh as usize].lh() as usize].lh(), -x0, -x1, -x2, -y0, -y1, -y2, false, n);
} else {
k = 1;
w = self.mem[lh as usize].rh();
'done_on3: {
loop {
if k == n {
break 'done_on3;
}
ww = self.mem[w as usize].rh();
if self.ab_vs_cd(dy, (self.mem[(ww + 1) as usize].int() - self.mem[(w + 1) as usize].int()).abs(), dx, (self.mem[(ww + 2) as usize].int() - self.mem[(w + 2) as usize].int()).abs()) >= 0 {
k = k + 1;
w = ww;
} else {
break 'done_on3;
}
}
}
if k == 1 {
t = 268435456 + 1;
} else {
ww = self.mem[w as usize].lh();
du = self.mem[(ww + 1) as usize].int() - self.mem[(w + 1) as usize].int();
dv = self.mem[(ww + 2) as usize].int() - self.mem[(w + 2) as usize].int();
if du.abs() >= dv.abs() {
s = self.make_fraction(dv, du);
t0 = self.take_fraction(x0, s) - y0;
t1 = self.take_fraction(x1, s) - y1;
t2 = self.take_fraction(x2, s) - y2;
} else {
s = self.make_fraction(du, dv);
t0 = x0 - self.take_fraction(y0, s);
t1 = x1 - self.take_fraction(y1, s);
t2 = x2 - self.take_fraction(y2, s);
}
t = self.crossing_point(-t0, -t1, -t2);
}
if t >= 268435456 {
self.fin_offset_prep(p, k, w, x0, x1, x2, y0, y1, y2, true, n);
} else {
self.split_for_offset(p, t);
r = self.mem[p as usize].rh();
x1a = x0 - self.take_fraction(x0 - x1, t);
x1 = x1 - self.take_fraction(x1 - x2, t);
x2a = x1a - self.take_fraction(x1a - x1, t);
y1a = y0 - self.take_fraction(y0 - y1, t);
y1 = y1 - self.take_fraction(y1 - y2, t);
y2a = y1a - self.take_fraction(y1a - y1, t);
self.fin_offset_prep(p, k, w, x0, x1a, x2a, y0, y1a, y2a, true, n);
x0 = x2a;
y0 = y2a;
t1 = t1 - self.take_fraction(t1 - t2, t);
if t1 < 0 {
t1 = 0;
}
t = self.crossing_point(0, t1, t2);
if t < 268435456 {
self.split_for_offset(r, t);
x1a = x1 - self.take_fraction(x1 - x2, t);
x1 = x0 - self.take_fraction(x0 - x1, t);
x0a = x1 - self.take_fraction(x1 - x1a, t);
y1a = y1 - self.take_fraction(y1 - y2, t);
y1 = y0 - self.take_fraction(y0 - y1, t);
y0a = y1 - self.take_fraction(y1 - y1a, t);
self.fin_offset_prep(self.mem[r as usize].rh(), k, w, x0a, x1a, x2, y0a, y1a, y2, true, n);
x2 = x0a;
y2 = y0a;
}
self.fin_offset_prep(r, k - 1, ww, -x0, -x1, -x2, -y0, -y1, -y2, false, n);
}
}
}
}
loop {
r = self.mem[p as usize].rh();
if self.mem[(p + 1) as usize].int() == self.mem[(p + 5) as usize].int() {
if self.mem[(p + 2) as usize].int() == self.mem[(p + 6) as usize].int() {
if self.mem[(p + 1) as usize].int() == self.mem[(r + 3) as usize].int() {
if self.mem[(p + 2) as usize].int() == self.mem[(r + 4) as usize].int() {
if self.mem[(p + 1) as usize].int() == self.mem[(r + 1) as usize].int() {
if self.mem[(p + 2) as usize].int() == self.mem[(r + 2) as usize].int() {
self.remove_cubic(p);
if r == q {
q = p;
}
r = p;
}
}
}
}
}
}
p = r;
if p == q { break; } }
}
}

pub fn skew_line_edges(&mut self, mut p: i32, mut w: i32, mut ww: i32) {
let mut x0: i32 = Default::default();
let mut y0: i32 = Default::default();
let mut x1: i32 = Default::default();
let mut y1: i32 = Default::default();
if (self.mem[(w + 1) as usize].int() != self.mem[(ww + 1) as usize].int()) || (self.mem[(w + 2) as usize].int() != self.mem[(ww + 2) as usize].int()) {
x0 = self.mem[(p + 1) as usize].int() + self.mem[(w + 1) as usize].int();
y0 = self.mem[(p + 2) as usize].int() + self.mem[(w + 2) as usize].int();
x1 = self.mem[(p + 1) as usize].int() + self.mem[(ww + 1) as usize].int();
y1 = self.mem[(p + 2) as usize].int() + self.mem[(ww + 2) as usize].int();
self.unskew(x0, y0, self.octant);
x0 = self.cur_x;
y0 = self.cur_y;
self.unskew(x1, y1, self.octant);
if self.internal[(TRACING_EDGES - 1) as usize] > 65536 {
self.print_nl(584);
self.print_two(x0, y0);
self.print(583);
self.print_two(self.cur_x, self.cur_y);
self.print_nl(285);
}
self.line_edges(x0, y0, self.cur_x, self.cur_y);
}
}

pub fn dual_moves(&mut self, mut h: i32, mut p: i32, mut q: i32) {
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut mm0: i32 = Default::default();
let mut mm1: i32 = Default::default();
let mut k: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut smooth_bot: i32 = Default::default();
let mut smooth_top: i32 = Default::default();
let mut xx: i32 = Default::default();
let mut yy: i32 = Default::default();
let mut xp: i32 = Default::default();
let mut yp: i32 = Default::default();
let mut delx: i32 = Default::default();
let mut dely: i32 = Default::default();
let mut tx: i32 = Default::default();
let mut ty: i32 = Default::default();
k = self.mem[h as usize].lh() + 1;
ww = self.mem[h as usize].rh();
w = self.mem[ww as usize].lh();
mm0 = self.floor_unscaled((self.mem[(p + 1) as usize].int() + self.mem[(w + 1) as usize].int()) - self.xy_corr[(self.octant - FIRST_OCTANT) as usize]);
mm1 = self.floor_unscaled((self.mem[(q + 1) as usize].int() + self.mem[(ww + 1) as usize].int()) - self.xy_corr[(self.octant - FIRST_OCTANT) as usize]);
for t2 in 1..=(self.n1 - self.n0) + 1 { n = t2;
self.env_move[n as usize] = mm1;
}
self.env_move[0] = mm0;
self.move_ptr = 0;
m = mm0;
r = p;
'done_on1: {
loop {
if r == q {
smooth_top = self.move_ptr;
}
while self.mem[r as usize].b1() != k {
xx = self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int();
yy = (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768;
if self.internal[(TRACING_EDGES - 1) as usize] > 65536 {
self.print_nl(585);
self.print_int(k);
self.print(586);
self.unskew(xx, yy - 32768, self.octant);
self.print_two(self.cur_x, self.cur_y);
}
if self.mem[r as usize].b1() < k {
k = k - 1;
w = self.mem[w as usize].lh();
xp = self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int();
yp = (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768;
if yp != yy {
ty = self.floor_scaled(yy - self.y_corr[(self.octant - FIRST_OCTANT) as usize]);
dely = yp - yy;
yy = yy - ty;
ty = (yp - self.y_corr[(self.octant - FIRST_OCTANT) as usize]) - ty;
if ty >= 65536 {
delx = xp - xx;
yy = 65536 - yy;
'done1_on5: {
loop {
if m < self.env_move[self.move_ptr as usize] {
let t6 = self.move_ptr as usize;
self.env_move[t6] = m;
}
tx = { let t7 = delx; let t8 = self.make_fraction(yy, dely); self.take_fraction(t7, t8) };
if (self.ab_vs_cd(tx, dely, delx, yy) + self.xy_corr[(self.octant - FIRST_OCTANT) as usize]) > 0 {
tx = tx - 1;
}
m = self.floor_unscaled(xx + tx);
ty = ty - 65536;
self.move_ptr = self.move_ptr + 1;
if ty < 65536 {
break 'done1_on5;
}
yy = yy + 65536;
}
}
if m < self.env_move[self.move_ptr as usize] {
let t9 = self.move_ptr as usize;
self.env_move[t9] = m;
}
}
}
} else {
k = k + 1;
w = self.mem[w as usize].rh();
xp = self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int();
yp = (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768;
}
if self.internal[(TRACING_EDGES - 1) as usize] > 65536 {
self.print(583);
self.unskew(xp, yp - 32768, self.octant);
self.print_two(self.cur_x, self.cur_y);
self.print_nl(285);
}
m = self.floor_unscaled(xp - self.xy_corr[(self.octant - FIRST_OCTANT) as usize]);
self.move_ptr = self.floor_unscaled(yp - self.y_corr[(self.octant - FIRST_OCTANT) as usize]) - self.n0;
if m < self.env_move[self.move_ptr as usize] {
let t10 = self.move_ptr as usize;
self.env_move[t10] = m;
}
}
if r == p {
smooth_bot = self.move_ptr;
}
if r == q {
break 'done_on1;
}
let t11 = self.move_ptr as usize;
self.move_[t11] = 1;
n = self.move_ptr;
s = self.mem[r as usize].rh();
self.make_moves(self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(r + 5) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(s + 3) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(s + 1) as usize].int() + self.mem[(w + 1) as usize].int(), (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, (self.mem[(r + 6) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, (self.mem[(s + 4) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, (self.mem[(s + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, self.xy_corr[(self.octant - FIRST_OCTANT) as usize], self.y_corr[(self.octant - FIRST_OCTANT) as usize]);
loop {
if m < self.env_move[n as usize] {
self.env_move[n as usize] = m;
}
m = (m + self.move_[n as usize]) - 1;
n = n + 1;
if n > self.move_ptr { break; } }
r = s;
}
}
let t13 = 0;
let t14 = (self.d0 + self.env_move[1]) - mm0;
self.move_[t13] = t14;
for t15 in 1..=self.move_ptr { n = t15;
let t16 = n as usize;
let t17 = (self.env_move[(n + 1) as usize] - self.env_move[n as usize]) + 1;
self.move_[t16] = t17;
}
let t18 = self.move_ptr as usize;
let t19 = self.move_[self.move_ptr as usize] - self.d1;
self.move_[t18] = t19;
if self.internal[(SMOOTHING - 1) as usize] > 0 {
self.smooth_moves(smooth_bot, smooth_top);
}
self.move_to_edges(self.m0, self.n0, self.m1, self.n1);
if self.mem[(q + 6) as usize].int() == DIAGONAL {
w = self.mem[h as usize].rh();
self.skew_line_edges(q, w, self.mem[w as usize].lh());
}
}

pub fn fill_envelope(&mut self, mut spec_head: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut h: i32 = Default::default();
let mut www: i32 = Default::default();
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut mm0: i32 = Default::default();
let mut mm1: i32 = Default::default();
let mut k: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut smooth_bot: i32 = Default::default();
let mut smooth_top: i32 = Default::default();
let mut xx: i32 = Default::default();
let mut yy: i32 = Default::default();
let mut xp: i32 = Default::default();
let mut yp: i32 = Default::default();
let mut delx: i32 = Default::default();
let mut dely: i32 = Default::default();
let mut tx: i32 = Default::default();
let mut ty: i32 = Default::default();
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.begin_edge_tracing();
}
p = spec_head;
loop {
self.octant = self.mem[(p + 3) as usize].int();
h = self.cur_pen + self.octant;
q = p;
while self.mem[q as usize].b1() != ENDPOINT {
q = self.mem[q as usize].rh();
}
w = self.mem[h as usize].rh();
if self.mem[(p + 4) as usize].int() == DIAGONAL {
w = self.mem[w as usize].lh();
}
if self.internal[(TRACING_EDGES - 1) as usize] > 65536 {
self.print_nl(580);
self.print(self.octant_dir[(self.octant - FIRST_OCTANT) as usize]);
self.print(558);
self.print_int(self.mem[h as usize].lh());
self.print(581);
if self.mem[h as usize].lh() != 1 {
self.print_char(115);
}
self.print(582);
self.unskew(self.mem[(p + 1) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(p + 2) as usize].int() + self.mem[(w + 2) as usize].int(), self.octant);
self.print_two(self.cur_x, self.cur_y);
ww = self.mem[h as usize].rh();
if self.mem[(q + 6) as usize].int() == DIAGONAL {
ww = self.mem[ww as usize].lh();
}
self.print(583);
self.unskew(self.mem[(q + 1) as usize].int() + self.mem[(ww + 1) as usize].int(), self.mem[(q + 2) as usize].int() + self.mem[(ww + 2) as usize].int(), self.octant);
self.print_two(self.cur_x, self.cur_y);
}
ww = self.mem[h as usize].rh();
www = ww;
if (self.octant_number[(self.octant - FIRST_OCTANT) as usize] & 1 != 0) {
www = self.mem[www as usize].lh();
} else {
ww = self.mem[ww as usize].lh();
}
if w != ww {
self.skew_line_edges(p, w, ww);
}
self.end_round(self.mem[(p + 1) as usize].int() + self.mem[(ww + 1) as usize].int(), self.mem[(p + 2) as usize].int() + self.mem[(ww + 2) as usize].int());
self.m0 = self.m1;
self.n0 = self.n1;
self.d0 = self.d1;
self.end_round(self.mem[(q + 1) as usize].int() + self.mem[(www + 1) as usize].int(), self.mem[(q + 2) as usize].int() + self.mem[(www + 2) as usize].int());
if (self.n1 - self.n0) >= MOVE_SIZE {
self.overflow(540, MOVE_SIZE);
}
self.offset_prep(p, h);
q = p;
while self.mem[q as usize].b1() != ENDPOINT {
q = self.mem[q as usize].rh();
}
if (self.octant_number[(self.octant - FIRST_OCTANT) as usize] & 1 != 0) {
k = 0;
w = self.mem[h as usize].rh();
ww = self.mem[w as usize].lh();
mm0 = self.floor_unscaled((self.mem[(p + 1) as usize].int() + self.mem[(w + 1) as usize].int()) - self.xy_corr[(self.octant - FIRST_OCTANT) as usize]);
mm1 = self.floor_unscaled((self.mem[(q + 1) as usize].int() + self.mem[(ww + 1) as usize].int()) - self.xy_corr[(self.octant - FIRST_OCTANT) as usize]);
for t2 in 0..=(self.n1 - self.n0) - 1 { n = t2;
self.env_move[n as usize] = mm0;
}
let t4 = (self.n1 - self.n0) as usize;
self.env_move[t4] = mm1;
self.move_ptr = 0;
m = mm0;
r = p;
let t5 = q as usize;
let t6 = self.mem[h as usize].lh() + 1;
self.mem[t5].set_b1(t6);
'done_on1: {
loop {
if r == q {
smooth_top = self.move_ptr;
}
while self.mem[r as usize].b1() != k {
xx = self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int();
yy = (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768;
if self.internal[(TRACING_EDGES - 1) as usize] > 65536 {
self.print_nl(585);
self.print_int(k);
self.print(586);
self.unskew(xx, yy - 32768, self.octant);
self.print_two(self.cur_x, self.cur_y);
}
if self.mem[r as usize].b1() > k {
k = k + 1;
w = self.mem[w as usize].rh();
xp = self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int();
yp = (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768;
if yp != yy {
ty = self.floor_scaled(yy - self.y_corr[(self.octant - FIRST_OCTANT) as usize]);
dely = yp - yy;
yy = yy - ty;
ty = (yp - self.y_corr[(self.octant - FIRST_OCTANT) as usize]) - ty;
if ty >= 65536 {
delx = xp - xx;
yy = 65536 - yy;
'done1_on7: {
loop {
tx = { let t8 = delx; let t9 = self.make_fraction(yy, dely); self.take_fraction(t8, t9) };
if (self.ab_vs_cd(tx, dely, delx, yy) + self.xy_corr[(self.octant - FIRST_OCTANT) as usize]) > 0 {
tx = tx - 1;
}
m = self.floor_unscaled(xx + tx);
if m > self.env_move[self.move_ptr as usize] {
let t10 = self.move_ptr as usize;
self.env_move[t10] = m;
}
ty = ty - 65536;
if ty < 65536 {
break 'done1_on7;
}
yy = yy + 65536;
self.move_ptr = self.move_ptr + 1;
}
}
}
}
} else {
k = k - 1;
w = self.mem[w as usize].lh();
xp = self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int();
yp = (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768;
}
if self.internal[(TRACING_EDGES - 1) as usize] > 65536 {
self.print(583);
self.unskew(xp, yp - 32768, self.octant);
self.print_two(self.cur_x, self.cur_y);
self.print_nl(285);
}
m = self.floor_unscaled(xp - self.xy_corr[(self.octant - FIRST_OCTANT) as usize]);
self.move_ptr = self.floor_unscaled(yp - self.y_corr[(self.octant - FIRST_OCTANT) as usize]) - self.n0;
if m > self.env_move[self.move_ptr as usize] {
let t11 = self.move_ptr as usize;
self.env_move[t11] = m;
}
}
if r == p {
smooth_bot = self.move_ptr;
}
if r == q {
break 'done_on1;
}
let t12 = self.move_ptr as usize;
self.move_[t12] = 1;
n = self.move_ptr;
s = self.mem[r as usize].rh();
self.make_moves(self.mem[(r + 1) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(r + 5) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(s + 3) as usize].int() + self.mem[(w + 1) as usize].int(), self.mem[(s + 1) as usize].int() + self.mem[(w + 1) as usize].int(), (self.mem[(r + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, (self.mem[(r + 6) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, (self.mem[(s + 4) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, (self.mem[(s + 2) as usize].int() + self.mem[(w + 2) as usize].int()) + 32768, self.xy_corr[(self.octant - FIRST_OCTANT) as usize], self.y_corr[(self.octant - FIRST_OCTANT) as usize]);
loop {
m = (m + self.move_[n as usize]) - 1;
if m > self.env_move[n as usize] {
self.env_move[n as usize] = m;
}
n = n + 1;
if n > self.move_ptr { break; } }
r = s;
}
}
let t14 = 0;
let t15 = (self.d0 + self.env_move[0]) - mm0;
self.move_[t14] = t15;
for t16 in 1..=self.move_ptr { n = t16;
let t17 = n as usize;
let t18 = (self.env_move[n as usize] - self.env_move[(n - 1) as usize]) + 1;
self.move_[t17] = t18;
}
let t19 = self.move_ptr as usize;
let t20 = self.move_[self.move_ptr as usize] - self.d1;
self.move_[t19] = t20;
if self.internal[(SMOOTHING - 1) as usize] > 0 {
self.smooth_moves(smooth_bot, smooth_top);
}
self.move_to_edges(self.m0, self.n0, self.m1, self.n1);
if self.mem[(q + 6) as usize].int() == AXIS {
w = self.mem[h as usize].rh();
self.skew_line_edges(q, self.mem[w as usize].lh(), w);
}
} else {
self.dual_moves(h, p, q);
}
self.mem[q as usize].set_b1(ENDPOINT);
p = self.mem[q as usize].rh();
if p == spec_head { break; } }
if self.internal[(TRACING_EDGES - 1) as usize] > 0 {
self.end_edge_tracing();
}
self.toss_knot_list(spec_head);
}

pub fn make_ellipse(&mut self, mut major_axis: i32, mut minor_axis: i32, mut theta: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut h: i32 = Default::default();
let mut alpha: i32 = Default::default();
let mut beta: i32 = Default::default();
let mut gamma: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut c: i32 = Default::default();
let mut d: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
let mut symmetric: bool = Default::default();
if (major_axis == minor_axis) || ((theta % 94371840) == 0) {
symmetric = true;
alpha = 0;
if ((theta / 94371840) & 1 != 0) {
beta = major_axis;
gamma = minor_axis;
self.n_sin = 268435456;
self.n_cos = 0;
} else {
beta = minor_axis;
gamma = major_axis;
theta = 0;
}
} else {
symmetric = false;
self.n_sin_cos(theta);
gamma = self.take_fraction(major_axis, self.n_sin);
delta = self.take_fraction(minor_axis, self.n_cos);
beta = self.pyth_add(gamma, delta);
alpha = { let t4 = { let t2 = major_axis; let t3 = self.make_fraction(gamma, beta); self.take_fraction(t2, t3) }; let t5 = self.n_cos; self.take_fraction(t4, t5) } - { let t8 = { let t6 = minor_axis; let t7 = self.make_fraction(delta, beta); self.take_fraction(t6, t7) }; let t9 = self.n_sin; self.take_fraction(t8, t9) };
alpha = (alpha + 32768) / 65536;
gamma = { let t10 = self.take_fraction(major_axis, self.n_cos); let t11 = self.take_fraction(minor_axis, self.n_sin); self.pyth_add(t10, t11) };
}
beta = (beta + 32768) / 65536;
gamma = (gamma + 32768) / 65536;
p = self.get_node(KNOT_NODE_SIZE);
q = self.get_node(KNOT_NODE_SIZE);
r = self.get_node(KNOT_NODE_SIZE);
if symmetric {
s = MEM_MIN;
} else {
s = self.get_node(KNOT_NODE_SIZE);
}
h = p;
self.mem[p as usize].set_rh(q);
self.mem[q as usize].set_rh(r);
self.mem[r as usize].set_rh(s);
if beta == 0 {
beta = 1;
}
if gamma == 0 {
gamma = 1;
}
if gamma <= alpha.abs() {
if alpha > 0 {
alpha = gamma - 1;
} else {
alpha = 1 - gamma;
}
}
self.mem[(p + 1) as usize].set_int(-(alpha * 32768));
self.mem[(p + 2) as usize].set_int(-(beta * 32768));
self.mem[(q + 1) as usize].set_int(gamma * 32768);
let t18 = (q + 2) as usize;
let t19 = self.mem[(p + 2) as usize].int();
self.mem[t18].set_int(t19);
let t20 = (r + 1) as usize;
let t21 = self.mem[(q + 1) as usize].int();
self.mem[t20].set_int(t21);
self.mem[(p + 5) as usize].set_int(0);
self.mem[(q + 3) as usize].set_int(-32768);
self.mem[(q + 5) as usize].set_int(32768);
self.mem[(r + 3) as usize].set_int(0);
self.mem[(r + 5) as usize].set_int(0);
self.mem[(p + 6) as usize].set_int(beta);
self.mem[(q + 6) as usize].set_int(gamma);
self.mem[(r + 6) as usize].set_int(beta);
self.mem[(q + 4) as usize].set_int(gamma + alpha);
if symmetric {
self.mem[(r + 2) as usize].set_int(0);
self.mem[(r + 4) as usize].set_int(beta);
} else {
let t33 = (r + 2) as usize;
let t34 = -self.mem[(p + 2) as usize].int();
self.mem[t33].set_int(t34);
self.mem[(r + 4) as usize].set_int(beta + beta);
let t36 = (s + 1) as usize;
let t37 = -self.mem[(p + 1) as usize].int();
self.mem[t36].set_int(t37);
let t38 = (s + 2) as usize;
let t39 = self.mem[(r + 2) as usize].int();
self.mem[t38].set_int(t39);
self.mem[(s + 3) as usize].set_int(32768);
self.mem[(s + 4) as usize].set_int(gamma - alpha);
}
'done_on1: {
loop {
u = self.mem[(p + 5) as usize].int() + self.mem[(q + 5) as usize].int();
v = self.mem[(q + 3) as usize].int() + self.mem[(r + 3) as usize].int();
c = self.mem[(p + 6) as usize].int() + self.mem[(q + 6) as usize].int();
delta = self.pyth_add(u, v);
if major_axis == minor_axis {
d = major_axis;
} else {
if theta == 0 {
alpha = u;
beta = v;
} else {
alpha = self.take_fraction(u, self.n_cos) + self.take_fraction(v, self.n_sin);
beta = self.take_fraction(v, self.n_cos) - self.take_fraction(u, self.n_sin);
}
alpha = self.make_fraction(alpha, delta);
beta = self.make_fraction(beta, delta);
d = { let t43 = self.take_fraction(major_axis, alpha); let t44 = self.take_fraction(minor_axis, beta); self.pyth_add(t43, t44) };
}
alpha = u.abs();
beta = v.abs();
if alpha < beta {
alpha = v.abs();
beta = u.abs();
}
if self.internal[(FILLIN - 1) as usize] != 0 {
d = d - { let t45 = self.internal[(FILLIN - 1) as usize]; let t46 = self.make_fraction(beta + beta, delta); self.take_fraction(t45, t46) };
}
d = self.take_fraction((d + 4) / 8, delta);
alpha = alpha / 32768;
if d < alpha {
d = alpha;
}
delta = c - d;
if delta > 0 {
if delta > self.mem[(r + 4) as usize].int() {
delta = self.mem[(r + 4) as usize].int();
}
if delta >= self.mem[(q + 4) as usize].int() {
delta = self.mem[(q + 4) as usize].int();
let t47 = (p + 6) as usize;
let t48 = c - delta;
self.mem[t47].set_int(t48);
self.mem[(p + 5) as usize].set_int(u);
self.mem[(q + 3) as usize].set_int(v);
let t51 = (q + 1) as usize;
let t52 = self.mem[(q + 1) as usize].int() - (delta * self.mem[(r + 3) as usize].int());
self.mem[t51].set_int(t52);
let t53 = (q + 2) as usize;
let t54 = self.mem[(q + 2) as usize].int() + (delta * self.mem[(q + 5) as usize].int());
self.mem[t53].set_int(t54);
let t55 = (r + 4) as usize;
let t56 = self.mem[(r + 4) as usize].int() - delta;
self.mem[t55].set_int(t56);
} else {
s = self.get_node(KNOT_NODE_SIZE);
self.mem[p as usize].set_rh(s);
self.mem[s as usize].set_rh(q);
let t59 = (s + 1) as usize;
let t60 = self.mem[(q + 1) as usize].int() + (delta * self.mem[(q + 3) as usize].int());
self.mem[t59].set_int(t60);
let t61 = (s + 2) as usize;
let t62 = self.mem[(q + 2) as usize].int() - (delta * self.mem[(p + 5) as usize].int());
self.mem[t61].set_int(t62);
let t63 = (q + 1) as usize;
let t64 = self.mem[(q + 1) as usize].int() - (delta * self.mem[(r + 3) as usize].int());
self.mem[t63].set_int(t64);
let t65 = (q + 2) as usize;
let t66 = self.mem[(q + 2) as usize].int() + (delta * self.mem[(q + 5) as usize].int());
self.mem[t65].set_int(t66);
let t67 = (s + 3) as usize;
let t68 = self.mem[(q + 3) as usize].int();
self.mem[t67].set_int(t68);
self.mem[(s + 5) as usize].set_int(u);
self.mem[(q + 3) as usize].set_int(v);
let t71 = (s + 6) as usize;
let t72 = c - delta;
self.mem[t71].set_int(t72);
let t73 = (s + 4) as usize;
let t74 = self.mem[(q + 4) as usize].int() - delta;
self.mem[t73].set_int(t74);
let t75 = (q + 4) as usize;
self.mem[t75].set_int(delta);
let t76 = (r + 4) as usize;
let t77 = self.mem[(r + 4) as usize].int() - delta;
self.mem[t76].set_int(t77);
}
} else {
p = q;
}
'found_on42: {
loop {
q = self.mem[p as usize].rh();
if q == MEM_MIN {
break 'done_on1;
}
if self.mem[(q + 4) as usize].int() == 0 {
let t78 = p as usize;
let t79 = self.mem[q as usize].rh();
self.mem[t78].set_rh(t79);
let t80 = (p + 6) as usize;
let t81 = self.mem[(q + 6) as usize].int();
self.mem[t80].set_int(t81);
let t82 = (p + 5) as usize;
let t83 = self.mem[(q + 5) as usize].int();
self.mem[t82].set_int(t83);
self.free_node(q, KNOT_NODE_SIZE);
} else {
r = self.mem[q as usize].rh();
if r == MEM_MIN {
break 'done_on1;
}
if self.mem[(r + 4) as usize].int() == 0 {
self.mem[p as usize].set_rh(r);
self.free_node(q, KNOT_NODE_SIZE);
p = r;
} else {
break 'found_on42;
}
}
}
}
}
}
if symmetric {
s = MEM_MIN;
q = h;
'done1_on85: {
loop {
r = self.get_node(KNOT_NODE_SIZE);
self.mem[r as usize].set_rh(s);
s = r;
let t87 = (s + 1) as usize;
let t88 = self.mem[(q + 1) as usize].int();
self.mem[t87].set_int(t88);
let t89 = (s + 2) as usize;
let t90 = -self.mem[(q + 2) as usize].int();
self.mem[t89].set_int(t90);
if q == p {
break 'done1_on85;
}
q = self.mem[q as usize].rh();
if self.mem[(q + 2) as usize].int() == 0 {
break 'done1_on85;
}
}
}
if self.mem[p as usize].rh() != MEM_MIN {
self.free_node(self.mem[p as usize].rh(), KNOT_NODE_SIZE);
}
self.mem[p as usize].set_rh(s);
beta = -self.mem[(h + 2) as usize].int();
while self.mem[(p + 2) as usize].int() != beta {
p = self.mem[p as usize].rh();
}
q = self.mem[p as usize].rh();
}
if q != MEM_MIN {
if self.mem[(h + 5) as usize].int() == 0 {
p = h;
h = self.mem[h as usize].rh();
self.free_node(p, KNOT_NODE_SIZE);
let t92 = (q + 1) as usize;
let t93 = -self.mem[(h + 1) as usize].int();
self.mem[t92].set_int(t93);
}
p = q;
} else {
q = p;
}
r = self.mem[h as usize].rh();
loop {
s = self.get_node(KNOT_NODE_SIZE);
self.mem[p as usize].set_rh(s);
p = s;
let t95 = (p + 1) as usize;
let t96 = -self.mem[(r + 1) as usize].int();
self.mem[t95].set_int(t96);
let t97 = (p + 2) as usize;
let t98 = -self.mem[(r + 2) as usize].int();
self.mem[t97].set_int(t98);
r = self.mem[r as usize].rh();
if r == q { break; } }
self.mem[p as usize].set_rh(h);
result = h;
result }

pub fn find_direction_time(&mut self, mut x: i32, mut y: i32, mut h: i32) -> i32 {
let mut result: i32 = Default::default();
let mut max: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut n: i32 = Default::default();
let mut tt: i32 = Default::default();
let mut x1: i32 = Default::default();
let mut x2: i32 = Default::default();
let mut x3: i32 = Default::default();
let mut y1: i32 = Default::default();
let mut y2: i32 = Default::default();
let mut y3: i32 = Default::default();
let mut theta: i32 = Default::default();
let mut phi: i32 = Default::default();
let mut t: i32 = Default::default();
'exit_on1: {
if x.abs() < y.abs() {
x = self.make_fraction(x, y.abs());
if y > 0 {
y = 268435456;
} else {
y = -268435456;
}
} else {
if x == 0 {
result = 0;
break 'exit_on1;
} else {
y = self.make_fraction(y, x.abs());
if x > 0 {
x = 268435456;
} else {
x = -268435456;
}
}
}
n = 0;
p = h;
'found_on1: {
'not_found_on1: {
loop {
if self.mem[p as usize].b1() == ENDPOINT {
break 'not_found_on1;
}
q = self.mem[p as usize].rh();
tt = 0;
x1 = self.mem[(p + 5) as usize].int() - self.mem[(p + 1) as usize].int();
x2 = self.mem[(q + 3) as usize].int() - self.mem[(p + 5) as usize].int();
x3 = self.mem[(q + 1) as usize].int() - self.mem[(q + 3) as usize].int();
y1 = self.mem[(p + 6) as usize].int() - self.mem[(p + 2) as usize].int();
y2 = self.mem[(q + 4) as usize].int() - self.mem[(p + 6) as usize].int();
y3 = self.mem[(q + 2) as usize].int() - self.mem[(q + 4) as usize].int();
max = x1.abs();
if x2.abs() > max {
max = x2.abs();
}
if x3.abs() > max {
max = x3.abs();
}
if y1.abs() > max {
max = y1.abs();
}
if y2.abs() > max {
max = y2.abs();
}
if y3.abs() > max {
max = y3.abs();
}
if max == 0 {
break 'found_on1;
}
while max < 134217728 {
max = max + max;
x1 = x1 + x1;
x2 = x2 + x2;
x3 = x3 + x3;
y1 = y1 + y1;
y2 = y2 + y2;
y3 = y3 + y3;
}
t = x1;
x1 = self.take_fraction(x1, x) + self.take_fraction(y1, y);
y1 = self.take_fraction(y1, x) - self.take_fraction(t, y);
t = x2;
x2 = self.take_fraction(x2, x) + self.take_fraction(y2, y);
y2 = self.take_fraction(y2, x) - self.take_fraction(t, y);
t = x3;
x3 = self.take_fraction(x3, x) + self.take_fraction(y3, y);
y3 = self.take_fraction(y3, x) - self.take_fraction(t, y);
if y1 == 0 {
if x1 >= 0 {
break 'found_on1;
}
}
if n > 0 {
theta = self.n_arg(x1, y1);
if theta >= 0 {
if phi <= 0 {
if phi >= (theta - 188743680) {
break 'found_on1;
}
}
}
if theta <= 0 {
if phi >= 0 {
if phi <= (theta + 188743680) {
break 'found_on1;
}
}
}
if p == h {
break 'not_found_on1;
}
}
if (x3 != 0) || (y3 != 0) {
phi = self.n_arg(x3, y3);
}
'done_on2: {
if x1 < 0 {
if x2 < 0 {
if x3 < 0 {
break 'done_on2;
}
}
}
if self.ab_vs_cd(y1, y3, y2, y2) == 0 {
if self.ab_vs_cd(y1, y2, 0, 0) < 0 {
t = self.make_fraction(y1, y1 - y2);
x1 = x1 - self.take_fraction(x1 - x2, t);
x2 = x2 - self.take_fraction(x2 - x3, t);
if (x1 - self.take_fraction(x1 - x2, t)) >= 0 {
tt = (t + 2048) / 4096;
break 'found_on1;
}
} else {
if y3 == 0 {
if y1 == 0 {
t = self.crossing_point(-x1, -x2, -x3);
if t <= 268435456 {
tt = (t + 2048) / 4096;
break 'found_on1;
}
if self.ab_vs_cd(x1, x3, x2, x2) <= 0 {
t = self.make_fraction(x1, x1 - x2);
tt = (t + 2048) / 4096;
break 'found_on1;
}
} else {
if x3 >= 0 {
tt = 65536;
break 'found_on1;
}
}
}
}
break 'done_on2;
}
if y1 <= 0 {
if y1 < 0 {
y1 = -y1;
y2 = -y2;
y3 = -y3;
} else {
if y2 > 0 {
y2 = -y2;
y3 = -y3;
}
}
}
t = self.crossing_point(y1, y2, y3);
if t > 268435456 {
break 'done_on2;
}
y2 = y2 - self.take_fraction(y2 - y3, t);
x1 = x1 - self.take_fraction(x1 - x2, t);
x2 = x2 - self.take_fraction(x2 - x3, t);
x1 = x1 - self.take_fraction(x1 - x2, t);
if x1 >= 0 {
tt = (t + 2048) / 4096;
break 'found_on1;
}
if y2 > 0 {
y2 = 0;
}
tt = t;
t = self.crossing_point(0, -y2, -y3);
if t > 268435456 {
break 'done_on2;
}
x1 = x1 - self.take_fraction(x1 - x2, t);
x2 = x2 - self.take_fraction(x2 - x3, t);
if (x1 - self.take_fraction(x1 - x2, t)) >= 0 {
t = tt - self.take_fraction(tt - 268435456, t);
tt = (t + 2048) / 4096;
break 'found_on1;
}
}
p = q;
n = n + 65536;
}
}
result = -65536;
break 'exit_on1;
}
result = n + tt;
}
result }

pub fn cubic_intersection(&mut self, mut p: i32, mut pp: i32) {
let mut q: i32 = Default::default();
let mut qq: i32 = Default::default();
self.time_to_go = MAX_PATIENCE;
self.max_t = 2;
q = self.mem[p as usize].rh();
qq = self.mem[pp as usize].rh();
self.bisect_ptr = INT_PACKETS;
let t2 = (self.bisect_ptr - 5) as usize;
let t3 = self.mem[(p + 5) as usize].int() - self.mem[(p + 1) as usize].int();
self.bisect_stack[t2] = t3;
let t4 = ((self.bisect_ptr - 5) + 1) as usize;
let t5 = self.mem[(q + 3) as usize].int() - self.mem[(p + 5) as usize].int();
self.bisect_stack[t4] = t5;
let t6 = ((self.bisect_ptr - 5) + 2) as usize;
let t7 = self.mem[(q + 1) as usize].int() - self.mem[(q + 3) as usize].int();
self.bisect_stack[t6] = t7;
if self.bisect_stack[(self.bisect_ptr - 5) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize] < 0 {
let t8 = ((self.bisect_ptr - 5) + 3) as usize;
let t9 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t8] = t9;
} else {
let t10 = ((self.bisect_ptr - 5) + 3) as usize;
let t11 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t10] = t11;
}
let t12 = ((self.bisect_ptr - 5) + 4) as usize;
let t13 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t12] = t13;
if self.bisect_stack[((self.bisect_ptr - 5) + 4) as usize] < 0 {
let t14 = ((self.bisect_ptr - 5) + 4) as usize;
self.bisect_stack[t14] = 0;
}
} else {
let t15 = ((self.bisect_ptr - 5) + 3) as usize;
let t16 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t15] = t16;
if self.bisect_stack[((self.bisect_ptr - 5) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 5) as usize] {
let t17 = ((self.bisect_ptr - 5) + 3) as usize;
let t18 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t17] = t18;
}
let t19 = ((self.bisect_ptr - 5) + 4) as usize;
let t20 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t19] = t20;
if self.bisect_stack[((self.bisect_ptr - 5) + 4) as usize] < 0 {
let t21 = ((self.bisect_ptr - 5) + 4) as usize;
self.bisect_stack[t21] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize] > 0 {
let t22 = ((self.bisect_ptr - 5) + 4) as usize;
let t23 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t22] = t23;
} else {
let t24 = ((self.bisect_ptr - 5) + 4) as usize;
let t25 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t24] = t25;
}
let t26 = ((self.bisect_ptr - 5) + 3) as usize;
let t27 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t26] = t27;
if self.bisect_stack[((self.bisect_ptr - 5) + 3) as usize] > 0 {
let t28 = ((self.bisect_ptr - 5) + 3) as usize;
self.bisect_stack[t28] = 0;
}
} else {
let t29 = ((self.bisect_ptr - 5) + 4) as usize;
let t30 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t29] = t30;
if self.bisect_stack[((self.bisect_ptr - 5) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 5) as usize] {
let t31 = ((self.bisect_ptr - 5) + 4) as usize;
let t32 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t31] = t32;
}
let t33 = ((self.bisect_ptr - 5) + 3) as usize;
let t34 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t33] = t34;
if self.bisect_stack[((self.bisect_ptr - 5) + 3) as usize] > 0 {
let t35 = ((self.bisect_ptr - 5) + 3) as usize;
self.bisect_stack[t35] = 0;
}
}
}
let t36 = (self.bisect_ptr - 10) as usize;
let t37 = self.mem[(p + 6) as usize].int() - self.mem[(p + 2) as usize].int();
self.bisect_stack[t36] = t37;
let t38 = ((self.bisect_ptr - 10) + 1) as usize;
let t39 = self.mem[(q + 4) as usize].int() - self.mem[(p + 6) as usize].int();
self.bisect_stack[t38] = t39;
let t40 = ((self.bisect_ptr - 10) + 2) as usize;
let t41 = self.mem[(q + 2) as usize].int() - self.mem[(q + 4) as usize].int();
self.bisect_stack[t40] = t41;
if self.bisect_stack[(self.bisect_ptr - 10) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize] < 0 {
let t42 = ((self.bisect_ptr - 10) + 3) as usize;
let t43 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t42] = t43;
} else {
let t44 = ((self.bisect_ptr - 10) + 3) as usize;
let t45 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t44] = t45;
}
let t46 = ((self.bisect_ptr - 10) + 4) as usize;
let t47 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t46] = t47;
if self.bisect_stack[((self.bisect_ptr - 10) + 4) as usize] < 0 {
let t48 = ((self.bisect_ptr - 10) + 4) as usize;
self.bisect_stack[t48] = 0;
}
} else {
let t49 = ((self.bisect_ptr - 10) + 3) as usize;
let t50 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t49] = t50;
if self.bisect_stack[((self.bisect_ptr - 10) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 10) as usize] {
let t51 = ((self.bisect_ptr - 10) + 3) as usize;
let t52 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t51] = t52;
}
let t53 = ((self.bisect_ptr - 10) + 4) as usize;
let t54 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t53] = t54;
if self.bisect_stack[((self.bisect_ptr - 10) + 4) as usize] < 0 {
let t55 = ((self.bisect_ptr - 10) + 4) as usize;
self.bisect_stack[t55] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize] > 0 {
let t56 = ((self.bisect_ptr - 10) + 4) as usize;
let t57 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t56] = t57;
} else {
let t58 = ((self.bisect_ptr - 10) + 4) as usize;
let t59 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t58] = t59;
}
let t60 = ((self.bisect_ptr - 10) + 3) as usize;
let t61 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t60] = t61;
if self.bisect_stack[((self.bisect_ptr - 10) + 3) as usize] > 0 {
let t62 = ((self.bisect_ptr - 10) + 3) as usize;
self.bisect_stack[t62] = 0;
}
} else {
let t63 = ((self.bisect_ptr - 10) + 4) as usize;
let t64 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t63] = t64;
if self.bisect_stack[((self.bisect_ptr - 10) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 10) as usize] {
let t65 = ((self.bisect_ptr - 10) + 4) as usize;
let t66 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t65] = t66;
}
let t67 = ((self.bisect_ptr - 10) + 3) as usize;
let t68 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t67] = t68;
if self.bisect_stack[((self.bisect_ptr - 10) + 3) as usize] > 0 {
let t69 = ((self.bisect_ptr - 10) + 3) as usize;
self.bisect_stack[t69] = 0;
}
}
}
let t70 = (self.bisect_ptr - 15) as usize;
let t71 = self.mem[(pp + 5) as usize].int() - self.mem[(pp + 1) as usize].int();
self.bisect_stack[t70] = t71;
let t72 = ((self.bisect_ptr - 15) + 1) as usize;
let t73 = self.mem[(qq + 3) as usize].int() - self.mem[(pp + 5) as usize].int();
self.bisect_stack[t72] = t73;
let t74 = ((self.bisect_ptr - 15) + 2) as usize;
let t75 = self.mem[(qq + 1) as usize].int() - self.mem[(qq + 3) as usize].int();
self.bisect_stack[t74] = t75;
if self.bisect_stack[(self.bisect_ptr - 15) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize] < 0 {
let t76 = ((self.bisect_ptr - 15) + 3) as usize;
let t77 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t76] = t77;
} else {
let t78 = ((self.bisect_ptr - 15) + 3) as usize;
let t79 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t78] = t79;
}
let t80 = ((self.bisect_ptr - 15) + 4) as usize;
let t81 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t80] = t81;
if self.bisect_stack[((self.bisect_ptr - 15) + 4) as usize] < 0 {
let t82 = ((self.bisect_ptr - 15) + 4) as usize;
self.bisect_stack[t82] = 0;
}
} else {
let t83 = ((self.bisect_ptr - 15) + 3) as usize;
let t84 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t83] = t84;
if self.bisect_stack[((self.bisect_ptr - 15) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 15) as usize] {
let t85 = ((self.bisect_ptr - 15) + 3) as usize;
let t86 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t85] = t86;
}
let t87 = ((self.bisect_ptr - 15) + 4) as usize;
let t88 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t87] = t88;
if self.bisect_stack[((self.bisect_ptr - 15) + 4) as usize] < 0 {
let t89 = ((self.bisect_ptr - 15) + 4) as usize;
self.bisect_stack[t89] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize] > 0 {
let t90 = ((self.bisect_ptr - 15) + 4) as usize;
let t91 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t90] = t91;
} else {
let t92 = ((self.bisect_ptr - 15) + 4) as usize;
let t93 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t92] = t93;
}
let t94 = ((self.bisect_ptr - 15) + 3) as usize;
let t95 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t94] = t95;
if self.bisect_stack[((self.bisect_ptr - 15) + 3) as usize] > 0 {
let t96 = ((self.bisect_ptr - 15) + 3) as usize;
self.bisect_stack[t96] = 0;
}
} else {
let t97 = ((self.bisect_ptr - 15) + 4) as usize;
let t98 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t97] = t98;
if self.bisect_stack[((self.bisect_ptr - 15) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 15) as usize] {
let t99 = ((self.bisect_ptr - 15) + 4) as usize;
let t100 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t99] = t100;
}
let t101 = ((self.bisect_ptr - 15) + 3) as usize;
let t102 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t101] = t102;
if self.bisect_stack[((self.bisect_ptr - 15) + 3) as usize] > 0 {
let t103 = ((self.bisect_ptr - 15) + 3) as usize;
self.bisect_stack[t103] = 0;
}
}
}
let t104 = (self.bisect_ptr - 20) as usize;
let t105 = self.mem[(pp + 6) as usize].int() - self.mem[(pp + 2) as usize].int();
self.bisect_stack[t104] = t105;
let t106 = ((self.bisect_ptr - 20) + 1) as usize;
let t107 = self.mem[(qq + 4) as usize].int() - self.mem[(pp + 6) as usize].int();
self.bisect_stack[t106] = t107;
let t108 = ((self.bisect_ptr - 20) + 2) as usize;
let t109 = self.mem[(qq + 2) as usize].int() - self.mem[(qq + 4) as usize].int();
self.bisect_stack[t108] = t109;
if self.bisect_stack[(self.bisect_ptr - 20) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize] < 0 {
let t110 = ((self.bisect_ptr - 20) + 3) as usize;
let t111 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t110] = t111;
} else {
let t112 = ((self.bisect_ptr - 20) + 3) as usize;
let t113 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t112] = t113;
}
let t114 = ((self.bisect_ptr - 20) + 4) as usize;
let t115 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t114] = t115;
if self.bisect_stack[((self.bisect_ptr - 20) + 4) as usize] < 0 {
let t116 = ((self.bisect_ptr - 20) + 4) as usize;
self.bisect_stack[t116] = 0;
}
} else {
let t117 = ((self.bisect_ptr - 20) + 3) as usize;
let t118 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t117] = t118;
if self.bisect_stack[((self.bisect_ptr - 20) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 20) as usize] {
let t119 = ((self.bisect_ptr - 20) + 3) as usize;
let t120 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t119] = t120;
}
let t121 = ((self.bisect_ptr - 20) + 4) as usize;
let t122 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t121] = t122;
if self.bisect_stack[((self.bisect_ptr - 20) + 4) as usize] < 0 {
let t123 = ((self.bisect_ptr - 20) + 4) as usize;
self.bisect_stack[t123] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize] > 0 {
let t124 = ((self.bisect_ptr - 20) + 4) as usize;
let t125 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t124] = t125;
} else {
let t126 = ((self.bisect_ptr - 20) + 4) as usize;
let t127 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t126] = t127;
}
let t128 = ((self.bisect_ptr - 20) + 3) as usize;
let t129 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t128] = t129;
if self.bisect_stack[((self.bisect_ptr - 20) + 3) as usize] > 0 {
let t130 = ((self.bisect_ptr - 20) + 3) as usize;
self.bisect_stack[t130] = 0;
}
} else {
let t131 = ((self.bisect_ptr - 20) + 4) as usize;
let t132 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t131] = t132;
if self.bisect_stack[((self.bisect_ptr - 20) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 20) as usize] {
let t133 = ((self.bisect_ptr - 20) + 4) as usize;
let t134 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t133] = t134;
}
let t135 = ((self.bisect_ptr - 20) + 3) as usize;
let t136 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t135] = t136;
if self.bisect_stack[((self.bisect_ptr - 20) + 3) as usize] > 0 {
let t137 = ((self.bisect_ptr - 20) + 3) as usize;
self.bisect_stack[t137] = 0;
}
}
}
self.delx = self.mem[(p + 1) as usize].int() - self.mem[(pp + 1) as usize].int();
self.dely = self.mem[(p + 2) as usize].int() - self.mem[(pp + 2) as usize].int();
self.tol = 0;
self.uv = self.bisect_ptr;
self.xy = self.bisect_ptr;
self.three_l = 0;
self.cur_t = 1;
self.cur_tt = 1;
'exit_on1: {
loop {
'continue_again138: loop {
if (self.delx - self.tol) <= (self.bisect_stack[((self.xy - 15) + 4) as usize] - self.bisect_stack[((self.uv - 5) + 3) as usize]) {
if (self.delx + self.tol) >= (self.bisect_stack[((self.xy - 15) + 3) as usize] - self.bisect_stack[((self.uv - 5) + 4) as usize]) {
if (self.dely - self.tol) <= (self.bisect_stack[((self.xy - 20) + 4) as usize] - self.bisect_stack[((self.uv - 10) + 3) as usize]) {
if (self.dely + self.tol) >= (self.bisect_stack[((self.xy - 20) + 3) as usize] - self.bisect_stack[((self.uv - 10) + 4) as usize]) {
if self.cur_t >= self.max_t {
if self.max_t == 131072 {
self.cur_t = (self.cur_t + 1) / 2;
self.cur_tt = (self.cur_tt + 1) / 2;
break 'exit_on1;
}
self.max_t = self.max_t + self.max_t;
self.appr_t = self.cur_t;
self.appr_tt = self.cur_tt;
}
let t139 = self.bisect_ptr as usize;
let t140 = self.delx;
self.bisect_stack[t139] = t140;
let t141 = (self.bisect_ptr + 1) as usize;
let t142 = self.dely;
self.bisect_stack[t141] = t142;
let t143 = (self.bisect_ptr + 2) as usize;
let t144 = self.tol;
self.bisect_stack[t143] = t144;
let t145 = (self.bisect_ptr + 3) as usize;
let t146 = self.uv;
self.bisect_stack[t145] = t146;
let t147 = (self.bisect_ptr + 4) as usize;
let t148 = self.xy;
self.bisect_stack[t147] = t148;
self.bisect_ptr = self.bisect_ptr + INT_INCREMENT;
self.cur_t = self.cur_t + self.cur_t;
self.cur_tt = self.cur_tt + self.cur_tt;
let t149 = ((self.bisect_ptr - INT_PACKETS) - 5) as usize;
let t150 = self.bisect_stack[(self.uv - 5) as usize];
self.bisect_stack[t149] = t150;
let t151 = ((self.bisect_ptr - 5) + 2) as usize;
let t152 = self.bisect_stack[((self.uv - 5) + 2) as usize];
self.bisect_stack[t151] = t152;
let t153 = (((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize;
let t154 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[((self.uv - 5) + 1) as usize]) / 2;
self.bisect_stack[t153] = t154;
let t155 = ((self.bisect_ptr - 5) + 1) as usize;
let t156 = (self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize] + self.bisect_stack[((self.uv - 5) + 1) as usize]) / 2;
self.bisect_stack[t155] = t156;
let t157 = (((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize;
let t158 = (self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) / 2;
self.bisect_stack[t157] = t158;
let t159 = (self.bisect_ptr - 5) as usize;
let t160 = self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize];
self.bisect_stack[t159] = t160;
if self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] < 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize] >= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize] < 0 {
let t161 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
let t162 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize];
self.bisect_stack[t161] = t162;
} else {
let t163 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
let t164 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize];
self.bisect_stack[t163] = t164;
}
let t165 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
let t166 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize];
self.bisect_stack[t165] = t166;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize] < 0 {
let t167 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
self.bisect_stack[t167] = 0;
}
} else {
let t168 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
let t169 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize];
self.bisect_stack[t168] = t169;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize] > self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] {
let t170 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
let t171 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize];
self.bisect_stack[t170] = t171;
}
let t172 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
let t173 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize];
self.bisect_stack[t172] = t173;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize] < 0 {
let t174 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
self.bisect_stack[t174] = 0;
}
}
} else {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize] <= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize] > 0 {
let t175 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
let t176 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize];
self.bisect_stack[t175] = t176;
} else {
let t177 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
let t178 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize];
self.bisect_stack[t177] = t178;
}
let t179 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
let t180 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize];
self.bisect_stack[t179] = t180;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize] > 0 {
let t181 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
self.bisect_stack[t181] = 0;
}
} else {
let t182 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
let t183 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 2) as usize];
self.bisect_stack[t182] = t183;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize] < self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] {
let t184 = (((self.bisect_ptr - INT_PACKETS) - 5) + 4) as usize;
let t185 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize];
self.bisect_stack[t184] = t185;
}
let t186 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
let t187 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 5) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 1) as usize];
self.bisect_stack[t186] = t187;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize] > 0 {
let t188 = (((self.bisect_ptr - INT_PACKETS) - 5) + 3) as usize;
self.bisect_stack[t188] = 0;
}
}
}
if self.bisect_stack[(self.bisect_ptr - 5) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize] < 0 {
let t189 = ((self.bisect_ptr - 5) + 3) as usize;
let t190 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t189] = t190;
} else {
let t191 = ((self.bisect_ptr - 5) + 3) as usize;
let t192 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t191] = t192;
}
let t193 = ((self.bisect_ptr - 5) + 4) as usize;
let t194 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t193] = t194;
if self.bisect_stack[((self.bisect_ptr - 5) + 4) as usize] < 0 {
let t195 = ((self.bisect_ptr - 5) + 4) as usize;
self.bisect_stack[t195] = 0;
}
} else {
let t196 = ((self.bisect_ptr - 5) + 3) as usize;
let t197 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t196] = t197;
if self.bisect_stack[((self.bisect_ptr - 5) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 5) as usize] {
let t198 = ((self.bisect_ptr - 5) + 3) as usize;
let t199 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t198] = t199;
}
let t200 = ((self.bisect_ptr - 5) + 4) as usize;
let t201 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t200] = t201;
if self.bisect_stack[((self.bisect_ptr - 5) + 4) as usize] < 0 {
let t202 = ((self.bisect_ptr - 5) + 4) as usize;
self.bisect_stack[t202] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize] > 0 {
let t203 = ((self.bisect_ptr - 5) + 4) as usize;
let t204 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t203] = t204;
} else {
let t205 = ((self.bisect_ptr - 5) + 4) as usize;
let t206 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t205] = t206;
}
let t207 = ((self.bisect_ptr - 5) + 3) as usize;
let t208 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t207] = t208;
if self.bisect_stack[((self.bisect_ptr - 5) + 3) as usize] > 0 {
let t209 = ((self.bisect_ptr - 5) + 3) as usize;
self.bisect_stack[t209] = 0;
}
} else {
let t210 = ((self.bisect_ptr - 5) + 4) as usize;
let t211 = (self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 5) + 2) as usize];
self.bisect_stack[t210] = t211;
if self.bisect_stack[((self.bisect_ptr - 5) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 5) as usize] {
let t212 = ((self.bisect_ptr - 5) + 4) as usize;
let t213 = self.bisect_stack[(self.bisect_ptr - 5) as usize];
self.bisect_stack[t212] = t213;
}
let t214 = ((self.bisect_ptr - 5) + 3) as usize;
let t215 = self.bisect_stack[(self.bisect_ptr - 5) as usize] + self.bisect_stack[((self.bisect_ptr - 5) + 1) as usize];
self.bisect_stack[t214] = t215;
if self.bisect_stack[((self.bisect_ptr - 5) + 3) as usize] > 0 {
let t216 = ((self.bisect_ptr - 5) + 3) as usize;
self.bisect_stack[t216] = 0;
}
}
}
let t217 = ((self.bisect_ptr - INT_PACKETS) - 10) as usize;
let t218 = self.bisect_stack[(self.uv - 10) as usize];
self.bisect_stack[t217] = t218;
let t219 = ((self.bisect_ptr - 10) + 2) as usize;
let t220 = self.bisect_stack[((self.uv - 10) + 2) as usize];
self.bisect_stack[t219] = t220;
let t221 = (((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize;
let t222 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[((self.uv - 10) + 1) as usize]) / 2;
self.bisect_stack[t221] = t222;
let t223 = ((self.bisect_ptr - 10) + 1) as usize;
let t224 = (self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize] + self.bisect_stack[((self.uv - 10) + 1) as usize]) / 2;
self.bisect_stack[t223] = t224;
let t225 = (((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize;
let t226 = (self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) / 2;
self.bisect_stack[t225] = t226;
let t227 = (self.bisect_ptr - 10) as usize;
let t228 = self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize];
self.bisect_stack[t227] = t228;
if self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] < 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize] >= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize] < 0 {
let t229 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
let t230 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize];
self.bisect_stack[t229] = t230;
} else {
let t231 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
let t232 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize];
self.bisect_stack[t231] = t232;
}
let t233 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
let t234 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize];
self.bisect_stack[t233] = t234;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize] < 0 {
let t235 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
self.bisect_stack[t235] = 0;
}
} else {
let t236 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
let t237 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize];
self.bisect_stack[t236] = t237;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize] > self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] {
let t238 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
let t239 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize];
self.bisect_stack[t238] = t239;
}
let t240 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
let t241 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize];
self.bisect_stack[t240] = t241;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize] < 0 {
let t242 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
self.bisect_stack[t242] = 0;
}
}
} else {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize] <= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize] > 0 {
let t243 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
let t244 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize];
self.bisect_stack[t243] = t244;
} else {
let t245 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
let t246 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize];
self.bisect_stack[t245] = t246;
}
let t247 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
let t248 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize];
self.bisect_stack[t247] = t248;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize] > 0 {
let t249 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
self.bisect_stack[t249] = 0;
}
} else {
let t250 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
let t251 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 2) as usize];
self.bisect_stack[t250] = t251;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize] < self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] {
let t252 = (((self.bisect_ptr - INT_PACKETS) - 10) + 4) as usize;
let t253 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize];
self.bisect_stack[t252] = t253;
}
let t254 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
let t255 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 10) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 1) as usize];
self.bisect_stack[t254] = t255;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize] > 0 {
let t256 = (((self.bisect_ptr - INT_PACKETS) - 10) + 3) as usize;
self.bisect_stack[t256] = 0;
}
}
}
if self.bisect_stack[(self.bisect_ptr - 10) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize] < 0 {
let t257 = ((self.bisect_ptr - 10) + 3) as usize;
let t258 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t257] = t258;
} else {
let t259 = ((self.bisect_ptr - 10) + 3) as usize;
let t260 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t259] = t260;
}
let t261 = ((self.bisect_ptr - 10) + 4) as usize;
let t262 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t261] = t262;
if self.bisect_stack[((self.bisect_ptr - 10) + 4) as usize] < 0 {
let t263 = ((self.bisect_ptr - 10) + 4) as usize;
self.bisect_stack[t263] = 0;
}
} else {
let t264 = ((self.bisect_ptr - 10) + 3) as usize;
let t265 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t264] = t265;
if self.bisect_stack[((self.bisect_ptr - 10) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 10) as usize] {
let t266 = ((self.bisect_ptr - 10) + 3) as usize;
let t267 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t266] = t267;
}
let t268 = ((self.bisect_ptr - 10) + 4) as usize;
let t269 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t268] = t269;
if self.bisect_stack[((self.bisect_ptr - 10) + 4) as usize] < 0 {
let t270 = ((self.bisect_ptr - 10) + 4) as usize;
self.bisect_stack[t270] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize] > 0 {
let t271 = ((self.bisect_ptr - 10) + 4) as usize;
let t272 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t271] = t272;
} else {
let t273 = ((self.bisect_ptr - 10) + 4) as usize;
let t274 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t273] = t274;
}
let t275 = ((self.bisect_ptr - 10) + 3) as usize;
let t276 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t275] = t276;
if self.bisect_stack[((self.bisect_ptr - 10) + 3) as usize] > 0 {
let t277 = ((self.bisect_ptr - 10) + 3) as usize;
self.bisect_stack[t277] = 0;
}
} else {
let t278 = ((self.bisect_ptr - 10) + 4) as usize;
let t279 = (self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 10) + 2) as usize];
self.bisect_stack[t278] = t279;
if self.bisect_stack[((self.bisect_ptr - 10) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 10) as usize] {
let t280 = ((self.bisect_ptr - 10) + 4) as usize;
let t281 = self.bisect_stack[(self.bisect_ptr - 10) as usize];
self.bisect_stack[t280] = t281;
}
let t282 = ((self.bisect_ptr - 10) + 3) as usize;
let t283 = self.bisect_stack[(self.bisect_ptr - 10) as usize] + self.bisect_stack[((self.bisect_ptr - 10) + 1) as usize];
self.bisect_stack[t282] = t283;
if self.bisect_stack[((self.bisect_ptr - 10) + 3) as usize] > 0 {
let t284 = ((self.bisect_ptr - 10) + 3) as usize;
self.bisect_stack[t284] = 0;
}
}
}
let t285 = ((self.bisect_ptr - INT_PACKETS) - 15) as usize;
let t286 = self.bisect_stack[(self.xy - 15) as usize];
self.bisect_stack[t285] = t286;
let t287 = ((self.bisect_ptr - 15) + 2) as usize;
let t288 = self.bisect_stack[((self.xy - 15) + 2) as usize];
self.bisect_stack[t287] = t288;
let t289 = (((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize;
let t290 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[((self.xy - 15) + 1) as usize]) / 2;
self.bisect_stack[t289] = t290;
let t291 = ((self.bisect_ptr - 15) + 1) as usize;
let t292 = (self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize] + self.bisect_stack[((self.xy - 15) + 1) as usize]) / 2;
self.bisect_stack[t291] = t292;
let t293 = (((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize;
let t294 = (self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) / 2;
self.bisect_stack[t293] = t294;
let t295 = (self.bisect_ptr - 15) as usize;
let t296 = self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize];
self.bisect_stack[t295] = t296;
if self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] < 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize] >= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize] < 0 {
let t297 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
let t298 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize];
self.bisect_stack[t297] = t298;
} else {
let t299 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
let t300 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize];
self.bisect_stack[t299] = t300;
}
let t301 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
let t302 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize];
self.bisect_stack[t301] = t302;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize] < 0 {
let t303 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
self.bisect_stack[t303] = 0;
}
} else {
let t304 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
let t305 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize];
self.bisect_stack[t304] = t305;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize] > self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] {
let t306 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
let t307 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize];
self.bisect_stack[t306] = t307;
}
let t308 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
let t309 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize];
self.bisect_stack[t308] = t309;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize] < 0 {
let t310 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
self.bisect_stack[t310] = 0;
}
}
} else {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize] <= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize] > 0 {
let t311 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
let t312 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize];
self.bisect_stack[t311] = t312;
} else {
let t313 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
let t314 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize];
self.bisect_stack[t313] = t314;
}
let t315 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
let t316 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize];
self.bisect_stack[t315] = t316;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize] > 0 {
let t317 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
self.bisect_stack[t317] = 0;
}
} else {
let t318 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
let t319 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 2) as usize];
self.bisect_stack[t318] = t319;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize] < self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] {
let t320 = (((self.bisect_ptr - INT_PACKETS) - 15) + 4) as usize;
let t321 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize];
self.bisect_stack[t320] = t321;
}
let t322 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
let t323 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 15) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 1) as usize];
self.bisect_stack[t322] = t323;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize] > 0 {
let t324 = (((self.bisect_ptr - INT_PACKETS) - 15) + 3) as usize;
self.bisect_stack[t324] = 0;
}
}
}
if self.bisect_stack[(self.bisect_ptr - 15) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize] < 0 {
let t325 = ((self.bisect_ptr - 15) + 3) as usize;
let t326 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t325] = t326;
} else {
let t327 = ((self.bisect_ptr - 15) + 3) as usize;
let t328 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t327] = t328;
}
let t329 = ((self.bisect_ptr - 15) + 4) as usize;
let t330 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t329] = t330;
if self.bisect_stack[((self.bisect_ptr - 15) + 4) as usize] < 0 {
let t331 = ((self.bisect_ptr - 15) + 4) as usize;
self.bisect_stack[t331] = 0;
}
} else {
let t332 = ((self.bisect_ptr - 15) + 3) as usize;
let t333 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t332] = t333;
if self.bisect_stack[((self.bisect_ptr - 15) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 15) as usize] {
let t334 = ((self.bisect_ptr - 15) + 3) as usize;
let t335 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t334] = t335;
}
let t336 = ((self.bisect_ptr - 15) + 4) as usize;
let t337 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t336] = t337;
if self.bisect_stack[((self.bisect_ptr - 15) + 4) as usize] < 0 {
let t338 = ((self.bisect_ptr - 15) + 4) as usize;
self.bisect_stack[t338] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize] > 0 {
let t339 = ((self.bisect_ptr - 15) + 4) as usize;
let t340 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t339] = t340;
} else {
let t341 = ((self.bisect_ptr - 15) + 4) as usize;
let t342 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t341] = t342;
}
let t343 = ((self.bisect_ptr - 15) + 3) as usize;
let t344 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t343] = t344;
if self.bisect_stack[((self.bisect_ptr - 15) + 3) as usize] > 0 {
let t345 = ((self.bisect_ptr - 15) + 3) as usize;
self.bisect_stack[t345] = 0;
}
} else {
let t346 = ((self.bisect_ptr - 15) + 4) as usize;
let t347 = (self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 15) + 2) as usize];
self.bisect_stack[t346] = t347;
if self.bisect_stack[((self.bisect_ptr - 15) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 15) as usize] {
let t348 = ((self.bisect_ptr - 15) + 4) as usize;
let t349 = self.bisect_stack[(self.bisect_ptr - 15) as usize];
self.bisect_stack[t348] = t349;
}
let t350 = ((self.bisect_ptr - 15) + 3) as usize;
let t351 = self.bisect_stack[(self.bisect_ptr - 15) as usize] + self.bisect_stack[((self.bisect_ptr - 15) + 1) as usize];
self.bisect_stack[t350] = t351;
if self.bisect_stack[((self.bisect_ptr - 15) + 3) as usize] > 0 {
let t352 = ((self.bisect_ptr - 15) + 3) as usize;
self.bisect_stack[t352] = 0;
}
}
}
let t353 = ((self.bisect_ptr - INT_PACKETS) - 20) as usize;
let t354 = self.bisect_stack[(self.xy - 20) as usize];
self.bisect_stack[t353] = t354;
let t355 = ((self.bisect_ptr - 20) + 2) as usize;
let t356 = self.bisect_stack[((self.xy - 20) + 2) as usize];
self.bisect_stack[t355] = t356;
let t357 = (((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize;
let t358 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[((self.xy - 20) + 1) as usize]) / 2;
self.bisect_stack[t357] = t358;
let t359 = ((self.bisect_ptr - 20) + 1) as usize;
let t360 = (self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize] + self.bisect_stack[((self.xy - 20) + 1) as usize]) / 2;
self.bisect_stack[t359] = t360;
let t361 = (((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize;
let t362 = (self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) / 2;
self.bisect_stack[t361] = t362;
let t363 = (self.bisect_ptr - 20) as usize;
let t364 = self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize];
self.bisect_stack[t363] = t364;
if self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] < 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize] >= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize] < 0 {
let t365 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
let t366 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize];
self.bisect_stack[t365] = t366;
} else {
let t367 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
let t368 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize];
self.bisect_stack[t367] = t368;
}
let t369 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
let t370 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize];
self.bisect_stack[t369] = t370;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize] < 0 {
let t371 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
self.bisect_stack[t371] = 0;
}
} else {
let t372 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
let t373 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize];
self.bisect_stack[t372] = t373;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize] > self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] {
let t374 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
let t375 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize];
self.bisect_stack[t374] = t375;
}
let t376 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
let t377 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize];
self.bisect_stack[t376] = t377;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize] < 0 {
let t378 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
self.bisect_stack[t378] = 0;
}
}
} else {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize] <= 0 {
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize] > 0 {
let t379 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
let t380 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize];
self.bisect_stack[t379] = t380;
} else {
let t381 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
let t382 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize];
self.bisect_stack[t381] = t382;
}
let t383 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
let t384 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize];
self.bisect_stack[t383] = t384;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize] > 0 {
let t385 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
self.bisect_stack[t385] = 0;
}
} else {
let t386 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
let t387 = (self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize]) + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 2) as usize];
self.bisect_stack[t386] = t387;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize] < self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] {
let t388 = (((self.bisect_ptr - INT_PACKETS) - 20) + 4) as usize;
let t389 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize];
self.bisect_stack[t388] = t389;
}
let t390 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
let t391 = self.bisect_stack[((self.bisect_ptr - INT_PACKETS) - 20) as usize] + self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 1) as usize];
self.bisect_stack[t390] = t391;
if self.bisect_stack[(((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize] > 0 {
let t392 = (((self.bisect_ptr - INT_PACKETS) - 20) + 3) as usize;
self.bisect_stack[t392] = 0;
}
}
}
if self.bisect_stack[(self.bisect_ptr - 20) as usize] < 0 {
if self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize] >= 0 {
if self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize] < 0 {
let t393 = ((self.bisect_ptr - 20) + 3) as usize;
let t394 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t393] = t394;
} else {
let t395 = ((self.bisect_ptr - 20) + 3) as usize;
let t396 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t395] = t396;
}
let t397 = ((self.bisect_ptr - 20) + 4) as usize;
let t398 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t397] = t398;
if self.bisect_stack[((self.bisect_ptr - 20) + 4) as usize] < 0 {
let t399 = ((self.bisect_ptr - 20) + 4) as usize;
self.bisect_stack[t399] = 0;
}
} else {
let t400 = ((self.bisect_ptr - 20) + 3) as usize;
let t401 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t400] = t401;
if self.bisect_stack[((self.bisect_ptr - 20) + 3) as usize] > self.bisect_stack[(self.bisect_ptr - 20) as usize] {
let t402 = ((self.bisect_ptr - 20) + 3) as usize;
let t403 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t402] = t403;
}
let t404 = ((self.bisect_ptr - 20) + 4) as usize;
let t405 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t404] = t405;
if self.bisect_stack[((self.bisect_ptr - 20) + 4) as usize] < 0 {
let t406 = ((self.bisect_ptr - 20) + 4) as usize;
self.bisect_stack[t406] = 0;
}
}
} else {
if self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize] <= 0 {
if self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize] > 0 {
let t407 = ((self.bisect_ptr - 20) + 4) as usize;
let t408 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t407] = t408;
} else {
let t409 = ((self.bisect_ptr - 20) + 4) as usize;
let t410 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t409] = t410;
}
let t411 = ((self.bisect_ptr - 20) + 3) as usize;
let t412 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t411] = t412;
if self.bisect_stack[((self.bisect_ptr - 20) + 3) as usize] > 0 {
let t413 = ((self.bisect_ptr - 20) + 3) as usize;
self.bisect_stack[t413] = 0;
}
} else {
let t414 = ((self.bisect_ptr - 20) + 4) as usize;
let t415 = (self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize]) + self.bisect_stack[((self.bisect_ptr - 20) + 2) as usize];
self.bisect_stack[t414] = t415;
if self.bisect_stack[((self.bisect_ptr - 20) + 4) as usize] < self.bisect_stack[(self.bisect_ptr - 20) as usize] {
let t416 = ((self.bisect_ptr - 20) + 4) as usize;
let t417 = self.bisect_stack[(self.bisect_ptr - 20) as usize];
self.bisect_stack[t416] = t417;
}
let t418 = ((self.bisect_ptr - 20) + 3) as usize;
let t419 = self.bisect_stack[(self.bisect_ptr - 20) as usize] + self.bisect_stack[((self.bisect_ptr - 20) + 1) as usize];
self.bisect_stack[t418] = t419;
if self.bisect_stack[((self.bisect_ptr - 20) + 3) as usize] > 0 {
let t420 = ((self.bisect_ptr - 20) + 3) as usize;
self.bisect_stack[t420] = 0;
}
}
}
self.uv = self.bisect_ptr - INT_PACKETS;
self.xy = self.bisect_ptr - INT_PACKETS;
self.delx = self.delx + self.delx;
self.dely = self.dely + self.dely;
self.tol = (self.tol - self.three_l) + self.tol_step;
self.tol = self.tol + self.tol;
self.three_l = self.three_l + self.tol_step;
continue 'continue_again138;
}
}
}
}
break; }
if self.time_to_go > 0 {
self.time_to_go = self.time_to_go - 1;
} else {
while self.appr_t < 65536 {
self.appr_t = self.appr_t + self.appr_t;
self.appr_tt = self.appr_tt + self.appr_tt;
}
self.cur_t = self.appr_t;
self.cur_tt = self.appr_tt;
break 'exit_on1;
}
'not_found_again138: loop {
if (self.cur_tt & 1 != 0) {
if (self.cur_t & 1 != 0) {
self.cur_t = self.cur_t / 2;
self.cur_tt = self.cur_tt / 2;
if self.cur_t == 0 {
break 'exit_on1;
}
self.bisect_ptr = self.bisect_ptr - INT_INCREMENT;
self.three_l = self.three_l - self.tol_step;
self.delx = self.bisect_stack[self.bisect_ptr as usize];
self.dely = self.bisect_stack[(self.bisect_ptr + 1) as usize];
self.tol = self.bisect_stack[(self.bisect_ptr + 2) as usize];
self.uv = self.bisect_stack[(self.bisect_ptr + 3) as usize];
self.xy = self.bisect_stack[(self.bisect_ptr + 4) as usize];
continue 'not_found_again138;
} else {
self.cur_t = self.cur_t + 1;
self.delx = ((self.delx + self.bisect_stack[(self.uv - 5) as usize]) + self.bisect_stack[((self.uv - 5) + 1) as usize]) + self.bisect_stack[((self.uv - 5) + 2) as usize];
self.dely = ((self.dely + self.bisect_stack[(self.uv - 10) as usize]) + self.bisect_stack[((self.uv - 10) + 1) as usize]) + self.bisect_stack[((self.uv - 10) + 2) as usize];
self.uv = self.uv + INT_PACKETS;
self.cur_tt = self.cur_tt - 1;
self.xy = self.xy - INT_PACKETS;
self.delx = ((self.delx + self.bisect_stack[(self.xy - 15) as usize]) + self.bisect_stack[((self.xy - 15) + 1) as usize]) + self.bisect_stack[((self.xy - 15) + 2) as usize];
self.dely = ((self.dely + self.bisect_stack[(self.xy - 20) as usize]) + self.bisect_stack[((self.xy - 20) + 1) as usize]) + self.bisect_stack[((self.xy - 20) + 2) as usize];
}
} else {
self.cur_tt = self.cur_tt + 1;
self.tol = self.tol + self.three_l;
self.delx = ((self.delx - self.bisect_stack[(self.xy - 15) as usize]) - self.bisect_stack[((self.xy - 15) + 1) as usize]) - self.bisect_stack[((self.xy - 15) + 2) as usize];
self.dely = ((self.dely - self.bisect_stack[(self.xy - 20) as usize]) - self.bisect_stack[((self.xy - 20) + 1) as usize]) - self.bisect_stack[((self.xy - 20) + 2) as usize];
self.xy = self.xy + INT_PACKETS;
}
break; }
}
}
}

pub fn path_intersection(&mut self, mut h: i32, mut hh: i32) {
let mut p: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut n: i32 = Default::default();
let mut nn: i32 = Default::default();
if self.mem[h as usize].b1() == ENDPOINT {
let t2 = (h + 5) as usize;
let t3 = self.mem[(h + 1) as usize].int();
self.mem[t2].set_int(t3);
let t4 = (h + 3) as usize;
let t5 = self.mem[(h + 1) as usize].int();
self.mem[t4].set_int(t5);
let t6 = (h + 6) as usize;
let t7 = self.mem[(h + 2) as usize].int();
self.mem[t6].set_int(t7);
let t8 = (h + 4) as usize;
let t9 = self.mem[(h + 2) as usize].int();
self.mem[t8].set_int(t9);
self.mem[h as usize].set_b1(EXPLICIT);
}
if self.mem[hh as usize].b1() == ENDPOINT {
let t11 = (hh + 5) as usize;
let t12 = self.mem[(hh + 1) as usize].int();
self.mem[t11].set_int(t12);
let t13 = (hh + 3) as usize;
let t14 = self.mem[(hh + 1) as usize].int();
self.mem[t13].set_int(t14);
let t15 = (hh + 6) as usize;
let t16 = self.mem[(hh + 2) as usize].int();
self.mem[t15].set_int(t16);
let t17 = (hh + 4) as usize;
let t18 = self.mem[(hh + 2) as usize].int();
self.mem[t17].set_int(t18);
self.mem[hh as usize].set_b1(EXPLICIT);
}
self.tol_step = 0;
'exit_on1: {
loop {
n = -65536;
p = h;
loop {
if self.mem[p as usize].b1() != ENDPOINT {
nn = -65536;
pp = hh;
loop {
if self.mem[pp as usize].b1() != ENDPOINT {
self.cubic_intersection(p, pp);
if self.cur_t > 0 {
self.cur_t = self.cur_t + n;
self.cur_tt = self.cur_tt + nn;
break 'exit_on1;
}
}
nn = nn + 65536;
pp = self.mem[pp as usize].rh();
if pp == hh { break; } }
}
n = n + 65536;
p = self.mem[p as usize].rh();
if p == h { break; } }
self.tol_step = self.tol_step + 3;
if self.tol_step > 3 { break; } }
self.cur_t = -65536;
self.cur_tt = -65536;
}
}

pub fn init_screen(&mut self) -> bool {
let mut result: bool = Default::default();
result = false;
result }

pub fn update_screen(&mut self) {
self.write_text(Stream::LogFile, "Calling UPDATESCREEN");
self.write_byte(Stream::LogFile, b'\n');
}

pub fn blank_rectangle(&mut self, mut left_col: i32, mut right_col: i32, mut top_row: i32, mut bot_row: i32) {
let mut r: i32 = Default::default();
let mut c: i32 = Default::default();
self.write_byte(Stream::LogFile, b'\n');
self.write_text(Stream::LogFile, "Calling BLANKRECTANGLE(");
self.write_int(Stream::LogFile, left_col);
self.write_byte(Stream::LogFile, 44);
self.write_int(Stream::LogFile, right_col);
self.write_byte(Stream::LogFile, 44);
self.write_int(Stream::LogFile, top_row);
self.write_byte(Stream::LogFile, 44);
self.write_int(Stream::LogFile, bot_row);
self.write_byte(Stream::LogFile, 41);
self.write_byte(Stream::LogFile, b'\n');
}

pub fn open_a_window(&mut self, mut k: i32, mut r0: i32, mut c0: i32, mut r1: i32, mut c1: i32, mut x: i32, mut y: i32) {
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
if r0 < 0 {
r0 = 0;
} else {
r0 = self.round_unscaled(r0);
}
r1 = self.round_unscaled(r1);
if r1 > SCREEN_DEPTH {
r1 = SCREEN_DEPTH;
}
if r1 < r0 {
if r0 > SCREEN_DEPTH {
r0 = r1;
} else {
r1 = r0;
}
}
if c0 < 0 {
c0 = 0;
} else {
c0 = self.round_unscaled(c0);
}
c1 = self.round_unscaled(c1);
if c1 > SCREEN_WIDTH {
c1 = SCREEN_WIDTH;
}
if c1 < c0 {
if c0 > SCREEN_WIDTH {
c0 = c1;
} else {
c1 = c0;
}
}
self.window_open[k as usize] = true;
let t2 = k as usize;
let t3 = self.window_time[k as usize] + 1;
self.window_time[t2] = t3;
self.left_col[k as usize] = c0;
self.right_col[k as usize] = c1;
self.top_row[k as usize] = r0;
self.bot_row[k as usize] = r1;
m = self.round_unscaled(x);
n = self.round_unscaled(y) - 1;
self.m_window[k as usize] = c0 - m;
self.n_window[k as usize] = r0 + n;
if !self.screen_started {
self.screen_ok = self.init_screen();
self.screen_started = true;
}
if self.screen_ok {
self.blank_rectangle(c0, c1, r0, r1);
self.update_screen();
}
}

pub fn disp_edges(&mut self, mut k: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut already_there: bool = Default::default();
let mut r: i32 = Default::default();
let mut n: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut b: i32 = Default::default();
let mut m: i32 = Default::default();
let mut mm: i32 = Default::default();
let mut d: i32 = Default::default();
let mut m_adjustment: i32 = Default::default();
let mut right_edge: i32 = Default::default();
let mut min_col: i32 = Default::default();
if self.screen_ok {
if self.left_col[k as usize] < self.right_col[k as usize] {
if self.top_row[k as usize] < self.bot_row[k as usize] {
already_there = false;
if self.mem[(self.cur_edges + 3) as usize].rh() == k {
if self.mem[(self.cur_edges + 4) as usize].int() == self.window_time[k as usize] {
already_there = true;
}
}
if !already_there {
self.blank_rectangle(self.left_col[k as usize], self.right_col[k as usize], self.top_row[k as usize], self.bot_row[k as usize]);
}
m_adjustment = self.m_window[k as usize] - self.mem[(self.cur_edges + 3) as usize].lh();
right_edge = 8 * (self.right_col[k as usize] - m_adjustment);
min_col = self.left_col[k as usize];
p = self.mem[self.cur_edges as usize].rh();
r = self.n_window[k as usize] - (self.mem[(self.cur_edges + 1) as usize].lh() - ZERO_FIELD);
while (p != self.cur_edges) && (r >= self.top_row[k as usize]) {
if r < self.bot_row[k as usize] {
'done_on1: {
if self.mem[(p + 1) as usize].lh() > (MEM_MIN + 1) {
self.sort_edges(p);
} else {
if self.mem[(p + 1) as usize].lh() == (MEM_MIN + 1) {
if already_there {
break 'done_on1;
}
}
}
self.mem[(p + 1) as usize].set_lh(MEM_MIN + 1);
n = 0;
ww = 0;
m = -1;
w = 0;
q = self.mem[(p + 1) as usize].rh();
self.row_transition[0] = min_col;
'found_on1: {
loop {
if q == 3000000 {
d = right_edge;
} else {
d = self.mem[q as usize].lh() - 0;
}
mm = (d / 8) + m_adjustment;
if mm != m {
if w <= 0 {
if ww > 0 {
if m > min_col {
if n == 0 {
if already_there {
b = WHITE;
n = n + 1;
} else {
b = BLACK;
}
} else {
n = n + 1;
}
self.row_transition[n as usize] = m;
}
}
} else {
if ww <= 0 {
if m > min_col {
if n == 0 {
b = BLACK;
}
n = n + 1;
self.row_transition[n as usize] = m;
}
}
}
m = mm;
w = ww;
}
if d >= right_edge {
break 'found_on1;
}
ww = (ww + (d % 8)) - ZERO_W;
q = self.mem[q as usize].rh();
}
}
if already_there || (ww > 0) {
if n == 0 {
if ww > 0 {
b = BLACK;
} else {
b = WHITE;
}
}
n = n + 1;
let t6 = n as usize;
let t7 = self.right_col[k as usize];
self.row_transition[t6] = t7;
} else {
if n == 0 {
break 'done_on1;
}
}
}
}
p = self.mem[p as usize].rh();
r = r - 1;
}
self.update_screen();
let t8 = k as usize;
let t9 = self.window_time[k as usize] + 1;
self.window_time[t8] = t9;
let t10 = (self.cur_edges + 3) as usize;
self.mem[t10].set_rh(k);
let t11 = (self.cur_edges + 4) as usize;
let t12 = self.window_time[k as usize];
self.mem[t11].set_int(t12);
}
}
}
}

pub fn max_coef(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut x: i32 = Default::default();
x = 0;
while self.mem[p as usize].lh() != MEM_MIN {
if self.mem[(p + 1) as usize].int().abs() > x {
x = self.mem[(p + 1) as usize].int().abs();
}
p = self.mem[p as usize].rh();
}
result = x;
result }

pub fn p_plus_q(&mut self, mut p: i32, mut q: i32, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut threshold: i32 = Default::default();
let mut v: i32 = Default::default();
if t == DEPENDENT {
threshold = FRACTION_THRESHOLD;
} else {
threshold = SCALED_THRESHOLD;
}
r = 3000000 - 1;
pp = self.mem[p as usize].lh();
qq = self.mem[q as usize].lh();
'done_on1: {
loop {
if pp == qq {
if pp == MEM_MIN {
break 'done_on1;
} else {
v = self.mem[(p + 1) as usize].int() + self.mem[(q + 1) as usize].int();
self.mem[(p + 1) as usize].set_int(v);
s = p;
p = self.mem[p as usize].rh();
pp = self.mem[p as usize].lh();
if v.abs() < threshold {
self.free_node(s, DEP_NODE_SIZE);
} else {
if v.abs() >= 626349397 {
if self.watch_coefs {
self.mem[qq as usize].set_b0(INDEPENDENT_NEEDING_FIX);
self.fix_needed = true;
}
}
self.mem[r as usize].set_rh(s);
r = s;
}
q = self.mem[q as usize].rh();
qq = self.mem[q as usize].lh();
}
} else {
if self.mem[(pp + 1) as usize].int() < self.mem[(qq + 1) as usize].int() {
s = self.get_node(DEP_NODE_SIZE);
self.mem[s as usize].set_lh(qq);
let t6 = (s + 1) as usize;
let t7 = self.mem[(q + 1) as usize].int();
self.mem[t6].set_int(t7);
q = self.mem[q as usize].rh();
qq = self.mem[q as usize].lh();
self.mem[r as usize].set_rh(s);
r = s;
} else {
self.mem[r as usize].set_rh(p);
r = p;
p = self.mem[p as usize].rh();
pp = self.mem[p as usize].lh();
}
}
}
}
let t10 = self.slow_add(self.mem[(p + 1) as usize].int(), self.mem[(q + 1) as usize].int());
let t11 = (p + 1) as usize;
self.mem[t11].set_int(t10);
self.mem[r as usize].set_rh(p);
self.dep_final = p;
result = self.mem[(3000000 - 1) as usize].rh();
result }

pub fn p_times_v(&mut self, mut p: i32, mut v: i32, mut t0: i32, mut t1: i32, mut v_is_scaled: bool) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut w: i32 = Default::default();
let mut threshold: i32 = Default::default();
let mut scaling_down: bool = Default::default();
if t0 != t1 {
scaling_down = true;
} else {
scaling_down = !v_is_scaled;
}
if t1 == DEPENDENT {
threshold = HALF_FRACTION_THRESHOLD;
} else {
threshold = HALF_SCALED_THRESHOLD;
}
r = 3000000 - 1;
while self.mem[p as usize].lh() != MEM_MIN {
if scaling_down {
w = self.take_fraction(v, self.mem[(p + 1) as usize].int());
} else {
w = self.take_scaled(v, self.mem[(p + 1) as usize].int());
}
if w.abs() <= threshold {
s = self.mem[p as usize].rh();
self.free_node(p, DEP_NODE_SIZE);
p = s;
} else {
if w.abs() >= 626349397 {
self.fix_needed = true;
let t1 = self.mem[p as usize].lh() as usize;
self.mem[t1].set_b0(INDEPENDENT_NEEDING_FIX);
}
self.mem[r as usize].set_rh(p);
r = p;
self.mem[(p + 1) as usize].set_int(w);
p = self.mem[p as usize].rh();
}
}
self.mem[r as usize].set_rh(p);
if v_is_scaled {
let t5 = self.take_scaled(self.mem[(p + 1) as usize].int(), v);
let t6 = (p + 1) as usize;
self.mem[t6].set_int(t5);
} else {
let t7 = self.take_fraction(self.mem[(p + 1) as usize].int(), v);
let t8 = (p + 1) as usize;
self.mem[t8].set_int(t7);
}
result = self.mem[(3000000 - 1) as usize].rh();
result }

pub fn p_with_x_becoming_q(&mut self, mut p: i32, mut x: i32, mut q: i32, mut t: i32) -> i32 {
let mut result: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut v: i32 = Default::default();
let mut sx: i32 = Default::default();
s = p;
r = 3000000 - 1;
sx = self.mem[(x + 1) as usize].int();
while self.mem[(self.mem[s as usize].lh() + 1) as usize].int() > sx {
r = s;
s = self.mem[s as usize].rh();
}
if self.mem[s as usize].lh() != x {
result = p;
} else {
self.mem[(3000000 - 1) as usize].set_rh(p);
let t2 = r as usize;
let t3 = self.mem[s as usize].rh();
self.mem[t2].set_rh(t3);
v = self.mem[(s + 1) as usize].int();
self.free_node(s, DEP_NODE_SIZE);
result = self.p_plus_fq(self.mem[(3000000 - 1) as usize].rh(), v, q, t, DEPENDENT);
}
result }

pub fn new_dep(&mut self, mut q: i32, mut p: i32) {
let mut r: i32 = Default::default();
self.mem[(q + 1) as usize].set_rh(p);
self.mem[(q + 1) as usize].set_lh((MEM_MIN + 3) + 10);
r = self.mem[((MEM_MIN + 3) + 10) as usize].rh();
let t3 = self.dep_final as usize;
self.mem[t3].set_rh(r);
let t4 = (r + 1) as usize;
let t5 = self.dep_final;
self.mem[t4].set_lh(t5);
self.mem[((MEM_MIN + 3) + 10) as usize].set_rh(q);
}

pub fn const_dependency(&mut self, mut v: i32) -> i32 {
let mut result: i32 = Default::default();
self.dep_final = self.get_node(DEP_NODE_SIZE);
let t1 = (self.dep_final + 1) as usize;
self.mem[t1].set_int(v);
let t2 = self.dep_final as usize;
self.mem[t2].set_lh(MEM_MIN);
result = self.dep_final;
result }

pub fn single_dependency(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut m: i32 = Default::default();
m = self.mem[(p + 1) as usize].int() % S_SCALE;
if m > 28 {
result = self.const_dependency(0);
} else {
q = self.get_node(DEP_NODE_SIZE);
let t1 = (q + 1) as usize;
let t2 = self.two_to_the[(28 - m) as usize];
self.mem[t1].set_int(t2);
self.mem[q as usize].set_lh(p);
let t4 = self.const_dependency(0);
let t5 = q as usize;
self.mem[t5].set_rh(t4);
result = q;
}
result }

pub fn copy_dep_list(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.get_node(DEP_NODE_SIZE);
self.dep_final = q;
'done_on1: {
loop {
let t2 = self.dep_final as usize;
let t3 = self.mem[p as usize].lh();
self.mem[t2].set_lh(t3);
let t4 = (self.dep_final + 1) as usize;
let t5 = self.mem[(p + 1) as usize].int();
self.mem[t4].set_int(t5);
if self.mem[self.dep_final as usize].lh() == MEM_MIN {
break 'done_on1;
}
let t6 = self.get_node(DEP_NODE_SIZE);
let t7 = self.dep_final as usize;
self.mem[t7].set_rh(t6);
self.dep_final = self.mem[self.dep_final as usize].rh();
p = self.mem[p as usize].rh();
}
}
result = q;
result }

pub fn linear_eq(&mut self, mut p: i32, mut t: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut s: i32 = Default::default();
let mut x: i32 = Default::default();
let mut n: i32 = Default::default();
let mut v: i32 = Default::default();
let mut prev_r: i32 = Default::default();
let mut final_node: i32 = Default::default();
let mut w: i32 = Default::default();
q = p;
r = self.mem[p as usize].rh();
v = self.mem[(q + 1) as usize].int();
while self.mem[r as usize].lh() != MEM_MIN {
if self.mem[(r + 1) as usize].int().abs() > v.abs() {
q = r;
v = self.mem[(r + 1) as usize].int();
}
r = self.mem[r as usize].rh();
}
x = self.mem[q as usize].lh();
n = self.mem[(x + 1) as usize].int() % S_SCALE;
s = 3000000 - 1;
self.mem[s as usize].set_rh(p);
r = p;
loop {
if r == q {
let t2 = s as usize;
let t3 = self.mem[r as usize].rh();
self.mem[t2].set_rh(t3);
self.free_node(r, DEP_NODE_SIZE);
} else {
w = self.make_fraction(self.mem[(r + 1) as usize].int(), v);
if w.abs() <= HALF_FRACTION_THRESHOLD {
let t4 = s as usize;
let t5 = self.mem[r as usize].rh();
self.mem[t4].set_rh(t5);
self.free_node(r, DEP_NODE_SIZE);
} else {
self.mem[(r + 1) as usize].set_int(-w);
s = r;
}
}
r = self.mem[s as usize].rh();
if self.mem[r as usize].lh() == MEM_MIN { break; } }
if t == PROTO_DEPENDENT {
let t7 = -self.make_scaled(self.mem[(r + 1) as usize].int(), v);
let t8 = (r + 1) as usize;
self.mem[t8].set_int(t7);
} else {
if v != (-268435456) {
let t9 = -self.make_fraction(self.mem[(r + 1) as usize].int(), v);
let t10 = (r + 1) as usize;
self.mem[t10].set_int(t9);
}
}
final_node = r;
p = self.mem[(3000000 - 1) as usize].rh();
if self.internal[(TRACING_EQUATIONS - 1) as usize] > 0 {
if self.interesting(x) {
self.begin_diagnostic();
self.print_nl(596);
self.print_variable_name(x);
w = n;
while w > 0 {
self.print(589);
w = w - 2;
}
self.print_char(61);
self.print_dependency(p, DEPENDENT);
self.end_diagnostic(false);
}
}
prev_r = (MEM_MIN + 3) + 10;
r = self.mem[((MEM_MIN + 3) + 10) as usize].rh();
while r != ((MEM_MIN + 3) + 10) {
s = self.mem[(r + 1) as usize].rh();
q = self.p_with_x_becoming_q(s, x, p, self.mem[r as usize].b0());
if self.mem[q as usize].lh() == MEM_MIN {
self.make_known(r, q);
} else {
self.mem[(r + 1) as usize].set_rh(q);
loop {
q = self.mem[q as usize].rh();
if self.mem[q as usize].lh() == MEM_MIN { break; } }
prev_r = q;
}
r = self.mem[prev_r as usize].rh();
}
if n > 0 {
s = 3000000 - 1;
self.mem[(3000000 - 1) as usize].set_rh(p);
r = p;
loop {
if n > 30 {
w = 0;
} else {
w = self.mem[(r + 1) as usize].int() / self.two_to_the[n as usize];
}
if (w.abs() <= HALF_FRACTION_THRESHOLD) && (self.mem[r as usize].lh() != MEM_MIN) {
let t13 = s as usize;
let t14 = self.mem[r as usize].rh();
self.mem[t13].set_rh(t14);
self.free_node(r, DEP_NODE_SIZE);
} else {
self.mem[(r + 1) as usize].set_int(w);
s = r;
}
r = self.mem[s as usize].rh();
if self.mem[s as usize].lh() == MEM_MIN { break; } }
p = self.mem[(3000000 - 1) as usize].rh();
}
if self.mem[p as usize].lh() == MEM_MIN {
self.mem[x as usize].set_b0(KNOWN);
let t17 = (x + 1) as usize;
let t18 = self.mem[(p + 1) as usize].int();
self.mem[t17].set_int(t18);
if self.mem[(x + 1) as usize].int().abs() >= 268435456 {
self.val_too_big(self.mem[(x + 1) as usize].int());
}
self.free_node(p, DEP_NODE_SIZE);
if self.cur_exp == x {
if self.cur_type == INDEPENDENT {
self.cur_exp = self.mem[(x + 1) as usize].int();
self.cur_type = KNOWN;
self.free_node(x, VALUE_NODE_SIZE);
}
}
} else {
self.mem[x as usize].set_b0(DEPENDENT);
self.dep_final = final_node;
self.new_dep(x, p);
if self.cur_exp == x {
if self.cur_type == INDEPENDENT {
self.cur_type = DEPENDENT;
}
}
}
if self.fix_needed {
self.fix_dependencies();
}
}

pub fn new_ring_entry(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.get_node(VALUE_NODE_SIZE);
self.mem[q as usize].set_b1(CAPSULE);
let t2 = q as usize;
let t3 = self.mem[p as usize].b0();
self.mem[t2].set_b0(t3);
if self.mem[(p + 1) as usize].int() == MEM_MIN {
self.mem[(q + 1) as usize].set_int(p);
} else {
let t5 = (q + 1) as usize;
let t6 = self.mem[(p + 1) as usize].int();
self.mem[t5].set_int(t6);
}
self.mem[(p + 1) as usize].set_int(q);
result = q;
result }

pub fn nonlinear_eq(&mut self, mut v: i32, mut p: i32, mut flush_p: bool) {
let mut t: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
t = self.mem[p as usize].b0() - UNKNOWN_TAG;
q = self.mem[(p + 1) as usize].int();
if flush_p {
self.mem[p as usize].set_b0(VACUOUS);
} else {
p = q;
}
loop {
r = self.mem[(q + 1) as usize].int();
self.mem[q as usize].set_b0(t);
match t {
2 => { // boolean_type
self.mem[(q + 1) as usize].set_int(v);
}
4 => { // string_type
self.mem[(q + 1) as usize].set_int(v);
if self.str_ref[v as usize] < MAX_STR_REF {
let t5 = v as usize;
let t6 = self.str_ref[v as usize] + 1;
self.str_ref[t5] = t6;
}
}
6 => { // pen_type
self.mem[(q + 1) as usize].set_int(v);
let t8 = v as usize;
let t9 = self.mem[v as usize].lh() + 1;
self.mem[t8].set_lh(t9);
}
9 => { // path_type
let t10 = self.copy_path(v);
let t11 = (q + 1) as usize;
self.mem[t11].set_int(t10);
}
11 => { // picture_type
let t12 = self.copy_edges(v);
let t13 = (q + 1) as usize;
self.mem[t13].set_int(t12);
}
_ => {
}
}
q = r;
if q == p { break; } }
}

pub fn ring_merge(&mut self, mut p: i32, mut q: i32) {
let mut r: i32 = Default::default();
r = self.mem[(p + 1) as usize].int();
'exit_on1: {
while r != p {
if r == q {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(599);
self.help_ptr = 2;
self.help_line[1] = 600;
self.help_line[0] = 601;
self.put_get_error();
break 'exit_on1;
}
r = self.mem[(r + 1) as usize].int();
}
r = self.mem[(p + 1) as usize].int();
let t4 = (p + 1) as usize;
let t5 = self.mem[(q + 1) as usize].int();
self.mem[t4].set_int(t5);
self.mem[(q + 1) as usize].set_int(r);
}
}

pub fn show_cmd_mod(&mut self, mut c: i32, mut m: i32) {
self.begin_diagnostic();
self.print_nl(123);
self.print_cmd_mod(c, m);
self.print_char(125);
self.end_diagnostic(false);
}

pub fn begin_token_list(&mut self, mut p: i32, mut t: i32) {
if self.input_ptr > self.max_in_stack {
self.max_in_stack = self.input_ptr;
if self.input_ptr == STACK_SIZE {
self.overflow(614, STACK_SIZE);
}
}
let t1 = self.input_ptr as usize;
let t2 = self.cur_input;
self.input_stack[t1] = t2;
self.input_ptr = self.input_ptr + 1;
self.cur_input.start_field = p;
self.cur_input.index_field = t;
self.cur_input.limit_field = self.param_ptr;
self.cur_input.loc_field = p;
}

pub fn end_token_list(&mut self) {
let mut p: i32 = Default::default();
'done_on1: {
if self.cur_input.index_field >= BACKED_UP {
if self.cur_input.index_field <= INSERTED {
self.flush_token_list(self.cur_input.start_field);
break 'done_on1;
} else {
self.delete_mac_ref(self.cur_input.start_field);
}
}
while self.param_ptr > self.cur_input.limit_field {
self.param_ptr = self.param_ptr - 1;
p = self.param_stack[self.param_ptr as usize];
if p != MEM_MIN {
if self.mem[p as usize].rh() == (MEM_MIN + 1) {
self.recycle_value(p);
self.free_node(p, VALUE_NODE_SIZE);
} else {
self.flush_token_list(p);
}
}
}
}
self.input_ptr = self.input_ptr - 1;
self.cur_input = self.input_stack[self.input_ptr as usize];
if self.interrupt != 0 {
self.pause_for_instructions();
}
}

pub fn encapsulate(&mut self, mut p: i32) {
self.cur_exp = self.get_node(VALUE_NODE_SIZE);
let t1 = self.cur_exp as usize;
let t2 = self.cur_type;
self.mem[t1].set_b0(t2);
let t3 = self.cur_exp as usize;
self.mem[t3].set_b1(CAPSULE);
self.new_dep(self.cur_exp, p);
}

pub fn install(&mut self, mut r: i32, mut q: i32) {
let mut p: i32 = Default::default();
if self.mem[q as usize].b0() == KNOWN {
let t1 = (r + 1) as usize;
let t2 = self.mem[(q + 1) as usize].int();
self.mem[t1].set_int(t2);
self.mem[r as usize].set_b0(KNOWN);
} else {
if self.mem[q as usize].b0() == INDEPENDENT {
p = self.single_dependency(q);
if p == self.dep_final {
self.mem[r as usize].set_b0(KNOWN);
self.mem[(r + 1) as usize].set_int(0);
self.free_node(p, DEP_NODE_SIZE);
} else {
self.mem[r as usize].set_b0(DEPENDENT);
self.new_dep(r, p);
}
} else {
let t7 = r as usize;
let t8 = self.mem[q as usize].b0();
self.mem[t7].set_b0(t8);
{ let t9 = r; let t10 = self.copy_dep_list(self.mem[(q + 1) as usize].rh()); self.new_dep(t9, t10) };
}
}
}

pub fn make_exp_copy(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut t: i32 = Default::default();
'restart_again1: loop {
self.cur_type = self.mem[p as usize].b0();
match self.cur_type {
1 | 2 | 16 => { // vacuous, boolean_type, known
self.cur_exp = self.mem[(p + 1) as usize].int();
}
3 | 5 | 7 | 12 | 10 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path
self.cur_exp = self.new_ring_entry(p);
}
4 => { // string_type
self.cur_exp = self.mem[(p + 1) as usize].int();
if self.str_ref[self.cur_exp as usize] < MAX_STR_REF {
let t2 = self.cur_exp as usize;
let t3 = self.str_ref[self.cur_exp as usize] + 1;
self.str_ref[t2] = t3;
}
}
6 => { // pen_type
self.cur_exp = self.mem[(p + 1) as usize].int();
let t4 = self.cur_exp as usize;
let t5 = self.mem[self.cur_exp as usize].lh() + 1;
self.mem[t4].set_lh(t5);
}
11 => { // picture_type
self.cur_exp = self.copy_edges(self.mem[(p + 1) as usize].int());
}
9 | 8 => { // path_type, future_pen
self.cur_exp = self.copy_path(self.mem[(p + 1) as usize].int());
}
13 | 14 => { // transform_type, pair_type
if self.mem[(p + 1) as usize].int() == MEM_MIN {
self.init_big_node(p);
}
t = self.get_node(VALUE_NODE_SIZE);
self.mem[t as usize].set_b1(CAPSULE);
let t7 = t as usize;
let t8 = self.cur_type;
self.mem[t7].set_b0(t8);
self.init_big_node(t);
q = self.mem[(p + 1) as usize].int() + self.big_node_size[(self.cur_type - TRANSFORM_TYPE) as usize];
r = self.mem[(t + 1) as usize].int() + self.big_node_size[(self.cur_type - TRANSFORM_TYPE) as usize];
loop {
q = q - 2;
r = r - 2;
self.install(r, q);
if q == self.mem[(p + 1) as usize].int() { break; } }
self.cur_exp = t;
}
17 | 18 => { // dependent, proto_dependent
{ let t9 = self.copy_dep_list(self.mem[(p + 1) as usize].rh()); self.encapsulate(t9) };
}
15 => { // numeric_type
if self.serial_no > (2147483647 - S_SCALE) {
self.overflow(587, self.serial_no / S_SCALE);
}
self.mem[p as usize].set_b0(INDEPENDENT);
self.serial_no = self.serial_no + S_SCALE;
let t11 = (p + 1) as usize;
let t12 = self.serial_no;
self.mem[t11].set_int(t12);
continue 'restart_again1;
}
19 => { // independent
q = self.single_dependency(p);
if q == self.dep_final {
self.cur_type = KNOWN;
self.cur_exp = 0;
self.free_node(q, DEP_NODE_SIZE);
} else {
self.cur_type = DEPENDENT;
self.encapsulate(q);
}
}
_ => {
self.confusion(800);
}
}
break; }
}

pub fn cur_tok(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut save_type: i32 = Default::default();
let mut save_exp: i32 = Default::default();
if self.cur_sym == 0 {
if self.cur_cmd == CAPSULE_TOKEN {
save_type = self.cur_type;
save_exp = self.cur_exp;
self.make_exp_copy(self.cur_mod);
p = self.stash_cur_exp();
self.mem[p as usize].set_rh(MEM_MIN);
self.cur_type = save_type;
self.cur_exp = save_exp;
} else {
p = self.get_node(TOKEN_NODE_SIZE);
let t2 = (p + 1) as usize;
let t3 = self.cur_mod;
self.mem[t2].set_int(t3);
self.mem[p as usize].set_b1(TOKEN);
if self.cur_cmd == NUMERIC_TOKEN {
self.mem[p as usize].set_b0(KNOWN);
} else {
self.mem[p as usize].set_b0(STRING_TYPE);
}
}
} else {
p = self.avail;
if p == MEM_MIN {
p = self.get_avail();
} else {
self.avail = self.mem[p as usize].rh();
self.mem[p as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
}
let t8 = p as usize;
let t9 = self.cur_sym;
self.mem[t8].set_lh(t9);
}
result = p;
result }

pub fn back_input(&mut self) {
let mut p: i32 = Default::default();
p = self.cur_tok();
while (self.cur_input.index_field > MAX_IN_OPEN) && (self.cur_input.loc_field == MEM_MIN) {
self.end_token_list();
}
self.begin_token_list(p, BACKED_UP);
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
if self.cur_input.index_field != self.in_open {
self.confusion(616);
}
if self.cur_input.name_field > 2 {
self.a_close(Stream::InputFile(self.cur_input.index_field));
}
self.input_ptr = self.input_ptr - 1;
self.cur_input = self.input_stack[self.input_ptr as usize];
self.in_open = self.in_open - 1;
}

pub fn check_outer_validity(&mut self) -> bool {
let mut result: bool = Default::default();
let mut p: i32 = Default::default();
if self.scanner_status == NORMAL {
result = true;
} else {
self.deletions_allowed = false;
if self.cur_sym != 0 {
p = self.get_avail();
let t1 = p as usize;
let t2 = self.cur_sym;
self.mem[t1].set_lh(t2);
self.begin_token_list(p, BACKED_UP);
}
if self.scanner_status > SKIPPING {
self.runaway();
if self.cur_sym == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(622);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(623);
}
self.print(624);
self.help_ptr = 4;
self.help_line[3] = 625;
self.help_line[2] = 626;
self.help_line[1] = 627;
self.help_line[0] = 628;
match self.scanner_status {
2 => { // flushing
self.print(629);
self.help_line[3] = 630;
self.cur_sym = (HASH_BASE + HASH_SIZE) + 6;
}
3 => { // absorbing
self.print(631);
self.help_line[3] = 632;
if self.warning_info == 0 {
self.cur_sym = (HASH_BASE + HASH_SIZE) + 10;
} else {
self.cur_sym = (HASH_BASE + HASH_SIZE) + 2;
let t9 = ((HASH_BASE + HASH_SIZE) + 2 - 1) as usize;
let t10 = self.warning_info;
self.eqtb[t9].set_rh(t10);
}
}
4 | 5 => { // var_defining, op_defining
self.print(633);
if self.scanner_status == OP_DEFINING {
self.slow_print(self.hash[(self.warning_info - 1) as usize].rh());
} else {
self.print_variable_name(self.warning_info);
}
self.cur_sym = (HASH_BASE + HASH_SIZE) + 8;
}
6 => { // loop_defining
self.print(634);
self.slow_print(self.hash[(self.warning_info - 1) as usize].rh());
self.print(635);
self.help_line[3] = 636;
self.cur_sym = (HASH_BASE + HASH_SIZE) + 7;
}
_ => {
}
}
self.ins_error();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(617);
self.print_int(self.warning_info);
self.help_ptr = 3;
self.help_line[2] = 618;
self.help_line[1] = 619;
self.help_line[0] = 620;
if self.cur_sym == 0 {
self.help_line[2] = 621;
}
self.cur_sym = (HASH_BASE + HASH_SIZE) + 9;
self.ins_error();
}
self.deletions_allowed = true;
result = false;
}
result }

pub fn firm_up_the_line(&mut self) {
let mut k: i32 = Default::default();
self.cur_input.limit_field = self.last;
if self.internal[(PAUSING - 1) as usize] > 0 {
if self.interaction > NONSTOP_MODE {
self.print_ln();
if self.cur_input.start_field < self.cur_input.limit_field {
for t1 in self.cur_input.start_field..=self.cur_input.limit_field - 1 { k = t1;
self.print(i32::from(self.buffer[k as usize]));
}
}
self.first = self.cur_input.limit_field;
self.print(653);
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

pub fn scan_toks(&mut self, mut terminator: i32, mut subst_list: i32, mut tail_end: i32, mut suffix_count: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut balance: i32 = Default::default();
p = 3000000 - 2;
balance = 1;
self.mem[(3000000 - 2) as usize].set_rh(MEM_MIN);
'done_on1: {
loop {
self.get_next();
if self.cur_sym > 0 {
q = subst_list;
'found_on3: {
while q != MEM_MIN {
if self.mem[q as usize].lh() == self.cur_sym {
self.cur_sym = self.mem[(q + 1) as usize].int();
self.cur_cmd = RELAX;
break 'found_on3;
}
q = self.mem[q as usize].rh();
}
}
if self.cur_cmd == terminator {
if self.cur_mod > 0 {
balance = balance + 1;
} else {
balance = balance - 1;
if balance == 0 {
break 'done_on1;
}
}
} else {
if self.cur_cmd == MACRO_SPECIAL {
if self.cur_mod == QUOTE {
self.get_next();
} else {
if self.cur_mod <= suffix_count {
self.cur_sym = (((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) - 1) + self.cur_mod;
}
}
}
}
}
let t4 = self.cur_tok();
let t5 = p as usize;
self.mem[t5].set_rh(t4);
p = self.mem[p as usize].rh();
}
}
self.mem[p as usize].set_rh(tail_end);
self.flush_node_list(subst_list);
result = self.mem[(3000000 - 2) as usize].rh();
result }

pub fn get_symbol(&mut self) {
'restart_again1: loop {
self.get_next();
if (self.cur_sym == 0) || (self.cur_sym > (HASH_BASE + HASH_SIZE)) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(665);
self.help_ptr = 3;
self.help_line[2] = 666;
self.help_line[1] = 667;
self.help_line[0] = 668;
if self.cur_sym > 0 {
self.help_line[2] = 669;
} else {
if self.cur_cmd == STRING_TOKEN {
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
if self.str_ref[self.cur_mod as usize] > 1 {
let t6 = self.cur_mod as usize;
let t7 = self.str_ref[self.cur_mod as usize] - 1;
self.str_ref[t6] = t7;
} else {
self.flush_string(self.cur_mod);
}
}
}
}
self.cur_sym = HASH_BASE + HASH_SIZE;
self.ins_error();
continue 'restart_again1;
}
break; }
}

pub fn get_clear_symbol(&mut self) {
self.get_symbol();
self.clear_symbol(self.cur_sym, false);
}

pub fn check_equals(&mut self) {
if self.cur_cmd != EQUALS {
if self.cur_cmd != ASSIGNMENT {
self.missing_err(61);
self.help_ptr = 5;
self.help_line[4] = 670;
self.help_line[3] = 671;
self.help_line[2] = 672;
self.help_line[1] = 673;
self.help_line[0] = 674;
self.back_error();
}
}
}

pub fn make_op_def(&mut self) {
let mut m: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
m = self.cur_mod;
self.get_symbol();
q = self.get_node(TOKEN_NODE_SIZE);
let t1 = q as usize;
let t2 = self.cur_sym;
self.mem[t1].set_lh(t2);
self.mem[(q + 1) as usize].set_int(((HASH_BASE + HASH_SIZE) + 12) + 1);
self.get_clear_symbol();
self.warning_info = self.cur_sym;
self.get_symbol();
p = self.get_node(TOKEN_NODE_SIZE);
let t4 = p as usize;
let t5 = self.cur_sym;
self.mem[t4].set_lh(t5);
self.mem[(p + 1) as usize].set_int((((HASH_BASE + HASH_SIZE) + 12) + 1) + 1);
self.mem[p as usize].set_rh(q);
self.get_next();
self.check_equals();
self.scanner_status = OP_DEFINING;
q = self.get_avail();
self.mem[q as usize].set_lh(MEM_MIN);
r = self.get_avail();
self.mem[q as usize].set_rh(r);
self.mem[r as usize].set_lh(GENERAL_MACRO);
let t11 = self.scan_toks(MACRO_DEF, p, MEM_MIN, 0);
let t12 = r as usize;
self.mem[t12].set_rh(t11);
self.scanner_status = NORMAL;
let t13 = (self.warning_info - 1) as usize;
self.eqtb[t13].set_lh(m);
let t14 = (self.warning_info - 1) as usize;
self.eqtb[t14].set_rh(q);
self.get_x_next();
}

pub fn check_delimiter(&mut self, mut l_delim: i32, mut r_delim: i32) {
'exit_on1: {
if self.cur_cmd == RIGHT_DELIMITER {
if self.cur_mod == l_delim {
break 'exit_on1;
}
}
if self.cur_sym != r_delim {
self.missing_err(self.hash[(r_delim - 1) as usize].rh());
self.help_ptr = 2;
self.help_line[1] = 922;
self.help_line[0] = 923;
self.back_error();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(924);
self.slow_print(self.hash[(r_delim - 1) as usize].rh());
self.print(925);
self.help_ptr = 3;
self.help_line[2] = 926;
self.help_line[1] = 927;
self.help_line[0] = 928;
self.error();
}
}
}

pub fn scan_declared_variable(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut x: i32 = Default::default();
let mut h: i32 = Default::default();
let mut t: i32 = Default::default();
let mut l: i32 = Default::default();
self.get_symbol();
x = self.cur_sym;
if self.cur_cmd != TAG_TOKEN {
self.clear_symbol(x, false);
}
h = self.get_avail();
self.mem[h as usize].set_lh(x);
t = h;
'done_on1: {
loop {
self.get_x_next();
if self.cur_sym == 0 {
break 'done_on1;
}
if self.cur_cmd != TAG_TOKEN {
if self.cur_cmd != INTERNAL_QUANTITY {
if self.cur_cmd == LEFT_BRACKET {
l = self.cur_sym;
self.get_x_next();
if self.cur_cmd != RIGHT_BRACKET {
self.back_input();
self.cur_sym = l;
self.cur_cmd = LEFT_BRACKET;
break 'done_on1;
} else {
self.cur_sym = COLLECTIVE_SUBSCRIPT;
}
} else {
break 'done_on1;
}
}
}
let t3 = self.get_avail();
let t4 = t as usize;
self.mem[t4].set_rh(t3);
t = self.mem[t as usize].rh();
let t5 = t as usize;
let t6 = self.cur_sym;
self.mem[t5].set_lh(t6);
}
}
if (self.eqtb[(x - 1) as usize].lh() % OUTER_TAG) != TAG_TOKEN {
self.clear_symbol(x, false);
}
if self.eqtb[(x - 1) as usize].rh() == MEM_MIN {
self.new_root(x);
}
result = h;
result }

pub fn scan_def(&mut self) {
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut k: i32 = Default::default();
let mut c: i32 = Default::default();
let mut r: i32 = Default::default();
let mut q: i32 = Default::default();
let mut p: i32 = Default::default();
let mut base: i32 = Default::default();
let mut l_delim: i32 = Default::default();
let mut r_delim: i32 = Default::default();
m = self.cur_mod;
c = GENERAL_MACRO;
self.mem[(3000000 - 2) as usize].set_rh(MEM_MIN);
q = self.get_avail();
self.mem[q as usize].set_lh(MEM_MIN);
r = MEM_MIN;
if m == START_DEF {
self.get_clear_symbol();
self.warning_info = self.cur_sym;
self.get_next();
self.scanner_status = OP_DEFINING;
n = 0;
let t3 = (self.warning_info - 1) as usize;
self.eqtb[t3].set_lh(DEFINED_MACRO);
let t4 = (self.warning_info - 1) as usize;
self.eqtb[t4].set_rh(q);
} else {
p = self.scan_declared_variable();
self.flush_variable(self.eqtb[(self.mem[p as usize].lh() - 1) as usize].rh(), self.mem[p as usize].rh(), true);
self.warning_info = self.find_variable(p);
self.flush_list(p);
if self.warning_info == MEM_MIN {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(681);
self.help_ptr = 2;
self.help_line[1] = 682;
self.help_line[0] = 683;
self.error();
self.warning_info = (((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2;
}
self.scanner_status = VAR_DEFINING;
n = 2;
if self.cur_cmd == MACRO_SPECIAL {
if self.cur_mod == MACRO_SUFFIX {
n = 3;
self.get_next();
}
}
let t7 = self.warning_info as usize;
let t8 = (UNSUFFIXED_MACRO - 2) + n;
self.mem[t7].set_b0(t8);
let t9 = (self.warning_info + 1) as usize;
self.mem[t9].set_int(q);
}
k = n;
if self.cur_cmd == LEFT_DELIMITER {
loop {
l_delim = self.cur_sym;
r_delim = self.cur_mod;
self.get_next();
if (self.cur_cmd == PARAM_TYPE) && (self.cur_mod >= (((HASH_BASE + HASH_SIZE) + 12) + 1)) {
base = self.cur_mod;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(684);
self.help_ptr = 1;
self.help_line[0] = 685;
self.back_error();
base = ((HASH_BASE + HASH_SIZE) + 12) + 1;
}
loop {
let t11 = self.get_avail();
let t12 = q as usize;
self.mem[t12].set_rh(t11);
q = self.mem[q as usize].rh();
self.mem[q as usize].set_lh(base + k);
self.get_symbol();
p = self.get_node(TOKEN_NODE_SIZE);
self.mem[(p + 1) as usize].set_int(base + k);
let t15 = p as usize;
let t16 = self.cur_sym;
self.mem[t15].set_lh(t16);
if k == PARAM_SIZE {
self.overflow(686, PARAM_SIZE);
}
k = k + 1;
self.mem[p as usize].set_rh(r);
r = p;
self.get_next();
if self.cur_cmd != COMMA { break; } }
self.check_delimiter(l_delim, r_delim);
self.get_next();
if self.cur_cmd != LEFT_DELIMITER { break; } }
}
if self.cur_cmd == PARAM_TYPE {
p = self.get_node(TOKEN_NODE_SIZE);
if self.cur_mod < (((HASH_BASE + HASH_SIZE) + 12) + 1) {
c = self.cur_mod;
self.mem[(p + 1) as usize].set_int((((HASH_BASE + HASH_SIZE) + 12) + 1) + k);
} else {
let t19 = (p + 1) as usize;
let t20 = self.cur_mod + k;
self.mem[t19].set_int(t20);
if self.cur_mod == (((HASH_BASE + HASH_SIZE) + 12) + 1) {
c = EXPR_MACRO;
} else {
if self.cur_mod == ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) {
c = SUFFIX_MACRO;
} else {
c = TEXT_MACRO;
}
}
}
if k == PARAM_SIZE {
self.overflow(686, PARAM_SIZE);
}
k = k + 1;
self.get_symbol();
let t21 = p as usize;
let t22 = self.cur_sym;
self.mem[t21].set_lh(t22);
self.mem[p as usize].set_rh(r);
r = p;
self.get_next();
if c == EXPR_MACRO {
if self.cur_cmd == OF_TOKEN {
c = OF_MACRO;
p = self.get_node(TOKEN_NODE_SIZE);
if k == PARAM_SIZE {
self.overflow(686, PARAM_SIZE);
}
self.mem[(p + 1) as usize].set_int((((HASH_BASE + HASH_SIZE) + 12) + 1) + k);
self.get_symbol();
let t25 = p as usize;
let t26 = self.cur_sym;
self.mem[t25].set_lh(t26);
self.mem[p as usize].set_rh(r);
r = p;
self.get_next();
}
}
}
self.check_equals();
p = self.get_avail();
self.mem[p as usize].set_lh(c);
self.mem[q as usize].set_rh(p);
if m == START_DEF {
let t30 = self.scan_toks(MACRO_DEF, r, MEM_MIN, n);
let t31 = p as usize;
self.mem[t31].set_rh(t30);
} else {
q = self.get_avail();
let t32 = q as usize;
let t33 = self.bg_loc;
self.mem[t32].set_lh(t33);
self.mem[p as usize].set_rh(q);
p = self.get_avail();
let t35 = p as usize;
let t36 = self.eg_loc;
self.mem[t35].set_lh(t36);
let t37 = self.scan_toks(MACRO_DEF, r, p, n);
let t38 = q as usize;
self.mem[t38].set_rh(t37);
}
if self.warning_info == ((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) {
self.flush_token_list(self.mem[(((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) + 1) as usize].int());
}
self.scanner_status = NORMAL;
self.get_x_next();
}

pub fn scan_primary(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut c: i32 = Default::default();
let mut my_var_flag: i32 = Default::default();
let mut l_delim: i32 = Default::default();
let mut r_delim: i32 = Default::default();
let mut group_line: i32 = Default::default();
let mut num: i32 = Default::default();
let mut denom: i32 = Default::default();
let mut pre_head: i32 = Default::default();
let mut post_head: i32 = Default::default();
let mut tail: i32 = Default::default();
let mut tt: i32 = Default::default();
let mut t: i32 = Default::default();
let mut macro_ref: i32 = Default::default();
my_var_flag = self.var_flag;
self.var_flag = 0;
'done_on1: {
'restart_again1: loop {
if self.arith_error {
self.clear_arith();
}
if self.interrupt != 0 {
if self.ok_to_interrupt {
self.back_input();
if self.interrupt != 0 {
self.pause_for_instructions();
}
self.get_x_next();
}
}
match self.cur_cmd {
31 => { // left_delimiter
l_delim = self.cur_sym;
r_delim = self.cur_mod;
self.get_x_next();
self.scan_expression();
if (self.cur_cmd == COMMA) && (self.cur_type >= KNOWN) {
p = self.get_node(VALUE_NODE_SIZE);
self.mem[p as usize].set_b0(PAIR_TYPE);
self.mem[p as usize].set_b1(CAPSULE);
self.init_big_node(p);
q = self.mem[(p + 1) as usize].int();
self.stash_in(q);
self.get_x_next();
self.scan_expression();
if self.cur_type < KNOWN {
self.disp_err(MEM_MIN, 775);
self.help_ptr = 4;
self.help_line[3] = 776;
self.help_line[2] = 777;
self.help_line[1] = 778;
self.help_line[0] = 779;
self.put_get_flush_error(0);
}
self.stash_in(q + 2);
self.check_delimiter(l_delim, r_delim);
self.cur_type = PAIR_TYPE;
self.cur_exp = p;
} else {
self.check_delimiter(l_delim, r_delim);
}
}
32 => { // begin_group
group_line = self.line;
if self.internal[(TRACING_COMMANDS - 1) as usize] > 0 {
self.show_cmd_mod(self.cur_cmd, self.cur_mod);
}
p = self.get_avail();
self.mem[p as usize].set_lh(0);
let t9 = p as usize;
let t10 = self.save_ptr;
self.mem[t9].set_rh(t10);
self.save_ptr = p;
loop {
self.do_statement();
if self.cur_cmd != SEMICOLON { break; } }
if self.cur_cmd != END_GROUP {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(780);
self.print_int(group_line);
self.print(781);
self.help_ptr = 2;
self.help_line[1] = 782;
self.help_line[0] = 783;
self.back_error();
self.cur_cmd = END_GROUP;
}
self.unsave();
if self.internal[(TRACING_COMMANDS - 1) as usize] > 0 {
self.show_cmd_mod(self.cur_cmd, self.cur_mod);
}
}
39 => { // string_token
self.cur_type = STRING_TYPE;
self.cur_exp = self.cur_mod;
}
42 => { // numeric_token
self.cur_exp = self.cur_mod;
self.cur_type = KNOWN;
self.get_x_next();
if self.cur_cmd != SLASH {
num = 0;
denom = 0;
} else {
self.get_x_next();
if self.cur_cmd != NUMERIC_TOKEN {
self.back_input();
self.cur_cmd = SLASH;
self.cur_mod = OVER;
self.cur_sym = (HASH_BASE + HASH_SIZE) + 4;
break 'done_on1;
}
num = self.cur_exp;
denom = self.cur_mod;
if denom == 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(784);
self.help_ptr = 1;
self.help_line[0] = 785;
self.error();
} else {
self.cur_exp = self.make_scaled(num, denom);
}
if self.arith_error {
self.clear_arith();
}
self.get_x_next();
}
if self.cur_cmd >= MIN_PRIMARY_COMMAND {
if self.cur_cmd < NUMERIC_TOKEN {
p = self.stash_cur_exp();
self.scan_primary();
if (num.abs() >= denom.abs()) || (self.cur_type < PAIR_TYPE) {
self.do_binary(p, TIMES);
} else {
self.frac_mult(num, denom);
self.free_node(p, VALUE_NODE_SIZE);
}
}
}
break 'done_on1;
}
33 => { // nullary
self.do_nullary(self.cur_mod);
}
34 | 30 | 36 | 43 => { // unary, type_name, cycle, plus_or_minus
c = self.cur_mod;
self.get_x_next();
self.scan_primary();
self.do_unary(c);
break 'done_on1;
}
37 => { // primary_binary
c = self.cur_mod;
self.get_x_next();
self.scan_expression();
if self.cur_cmd != OF_TOKEN {
self.missing_err(479);
self.print(715);
self.print_cmd_mod(PRIMARY_BINARY, c);
self.help_ptr = 1;
self.help_line[0] = 716;
self.back_error();
}
p = self.stash_cur_exp();
self.get_x_next();
self.scan_primary();
self.do_binary(p, c);
break 'done_on1;
}
35 => { // str_op
self.get_x_next();
self.scan_suffix();
self.old_setting = self.selector;
self.selector = NEW_STRING;
self.show_token_list(self.cur_exp, MEM_MIN, 100000, 0);
self.flush_token_list(self.cur_exp);
self.cur_exp = self.make_string();
self.selector = self.old_setting;
self.cur_type = STRING_TYPE;
break 'done_on1;
}
40 => { // internal_quantity
q = self.cur_mod;
if my_var_flag == ASSIGNMENT {
self.get_x_next();
if self.cur_cmd == ASSIGNMENT {
self.cur_exp = self.get_avail();
let t15 = self.cur_exp as usize;
let t16 = ((q + HASH_BASE) + HASH_SIZE) + 12;
self.mem[t15].set_lh(t16);
self.cur_type = TOKEN_LIST;
break 'done_on1;
}
self.back_input();
}
self.cur_type = KNOWN;
self.cur_exp = self.internal[(q - 1) as usize];
}
38 => { // capsule_token
self.make_exp_copy(self.cur_mod);
}
41 => { // tag_token
pre_head = self.avail;
if pre_head == MEM_MIN {
pre_head = self.get_avail();
} else {
self.avail = self.mem[pre_head as usize].rh();
self.mem[pre_head as usize].set_rh(MEM_MIN);
self.dyn_used = self.dyn_used + 1;
}
tail = pre_head;
post_head = MEM_MIN;
tt = VACUOUS;
'done1_on17: {
loop {
t = self.cur_tok();
self.mem[tail as usize].set_rh(t);
if tt != UNDEFINED {
p = self.mem[pre_head as usize].rh();
q = self.mem[p as usize].lh();
tt = UNDEFINED;
'done2_on20: {
if (self.eqtb[(q - 1) as usize].lh() % OUTER_TAG) == TAG_TOKEN {
q = self.eqtb[(q - 1) as usize].rh();
if q == MEM_MIN {
break 'done2_on20;
}
loop {
p = self.mem[p as usize].rh();
if p == MEM_MIN {
tt = self.mem[q as usize].b0();
break 'done2_on20;
}
if self.mem[q as usize].b0() != STRUCTURED {
break 'done2_on20;
}
q = self.mem[self.mem[(q + 1) as usize].lh() as usize].rh();
if p >= self.hi_mem_min {
loop {
q = self.mem[q as usize].rh();
if self.mem[(q + 2) as usize].lh() >= self.mem[p as usize].lh() { break; } }
if self.mem[(q + 2) as usize].lh() > self.mem[p as usize].lh() {
break 'done2_on20;
}
}
}
}
}
if tt >= UNSUFFIXED_MACRO {
self.mem[tail as usize].set_rh(MEM_MIN);
if tt > UNSUFFIXED_MACRO {
post_head = self.get_avail();
tail = post_head;
self.mem[tail as usize].set_rh(t);
tt = UNDEFINED;
macro_ref = self.mem[(q + 1) as usize].int();
let t23 = macro_ref as usize;
let t24 = self.mem[macro_ref as usize].lh() + 1;
self.mem[t23].set_lh(t24);
} else {
p = self.get_avail();
let t25 = pre_head as usize;
let t26 = self.mem[pre_head as usize].rh();
self.mem[t25].set_lh(t26);
self.mem[pre_head as usize].set_rh(p);
self.mem[p as usize].set_lh(t);
self.macro_call(self.mem[(q + 1) as usize].int(), pre_head, MEM_MIN);
self.get_x_next();
continue 'restart_again1;
}
}
}
self.get_x_next();
tail = t;
if self.cur_cmd == LEFT_BRACKET {
self.get_x_next();
self.scan_expression();
if self.cur_cmd != RIGHT_BRACKET {
self.back_input();
self.back_expr();
self.cur_cmd = LEFT_BRACKET;
self.cur_mod = 0;
self.cur_sym = (HASH_BASE + HASH_SIZE) + 3;
} else {
if self.cur_type != KNOWN {
self.bad_subscript();
}
self.cur_cmd = NUMERIC_TOKEN;
self.cur_mod = self.cur_exp;
self.cur_sym = 0;
}
}
if self.cur_cmd > MAX_SUFFIX_TOKEN {
break 'done1_on17;
}
if self.cur_cmd < MIN_SUFFIX_TOKEN {
break 'done1_on17;
}
}
}
if post_head != MEM_MIN {
self.back_input();
p = self.get_avail();
q = self.mem[post_head as usize].rh();
let t29 = pre_head as usize;
let t30 = self.mem[pre_head as usize].rh();
self.mem[t29].set_lh(t30);
self.mem[pre_head as usize].set_rh(post_head);
self.mem[post_head as usize].set_lh(q);
self.mem[post_head as usize].set_rh(p);
let t34 = p as usize;
let t35 = self.mem[q as usize].rh();
self.mem[t34].set_lh(t35);
self.mem[q as usize].set_rh(MEM_MIN);
self.macro_call(macro_ref, pre_head, MEM_MIN);
let t37 = macro_ref as usize;
let t38 = self.mem[macro_ref as usize].lh() - 1;
self.mem[t37].set_lh(t38);
self.get_x_next();
continue 'restart_again1;
}
q = self.mem[pre_head as usize].rh();
let t39 = pre_head as usize;
let t40 = self.avail;
self.mem[t39].set_rh(t40);
self.avail = pre_head;
self.dyn_used = self.dyn_used - 1;
if self.cur_cmd == my_var_flag {
self.cur_type = TOKEN_LIST;
self.cur_exp = q;
break 'done_on1;
}
p = self.find_variable(q);
if p != MEM_MIN {
self.make_exp_copy(p);
} else {
self.obliterated(q);
self.help_line[2] = 797;
self.help_line[1] = 798;
self.help_line[0] = 799;
self.put_get_flush_error(0);
}
self.flush_node_list(q);
break 'done_on1;
}
_ => {
self.bad_exp(769);
continue 'restart_again1;
}
}
break; }
self.get_x_next();
}
if self.cur_cmd == LEFT_BRACKET {
if self.cur_type >= KNOWN {
p = self.stash_cur_exp();
self.get_x_next();
self.scan_expression();
if self.cur_cmd != COMMA {
self.back_input();
self.back_expr();
self.cur_cmd = LEFT_BRACKET;
self.cur_mod = 0;
self.cur_sym = (HASH_BASE + HASH_SIZE) + 3;
self.unstash_cur_exp(p);
} else {
q = self.stash_cur_exp();
self.get_x_next();
self.scan_expression();
if self.cur_cmd != RIGHT_BRACKET {
self.missing_err(93);
self.help_ptr = 3;
self.help_line[2] = 801;
self.help_line[1] = 802;
self.help_line[0] = 697;
self.back_error();
}
r = self.stash_cur_exp();
self.make_exp_copy(q);
self.do_binary(r, MINUS);
self.do_binary(p, TIMES);
self.do_binary(q, PLUS);
self.get_x_next();
}
}
}
}

pub fn scan_secondary(&mut self) {
let mut p: i32 = Default::default();
let mut c: i32 = Default::default();
let mut d: i32 = Default::default();
let mut mac_name: i32 = Default::default();
'restart_again1: loop {
if (self.cur_cmd < MIN_PRIMARY_COMMAND) || (self.cur_cmd > MAX_PRIMARY_COMMAND) {
self.bad_exp(804);
}
self.scan_primary();
'continue_again1: loop {
if self.cur_cmd <= MAX_SECONDARY_COMMAND {
if self.cur_cmd >= MIN_SECONDARY_COMMAND {
p = self.stash_cur_exp();
c = self.cur_mod;
d = self.cur_cmd;
if d == SECONDARY_PRIMARY_MACRO {
mac_name = self.cur_sym;
let t2 = c as usize;
let t3 = self.mem[c as usize].lh() + 1;
self.mem[t2].set_lh(t3);
}
self.get_x_next();
self.scan_primary();
if d != SECONDARY_PRIMARY_MACRO {
self.do_binary(p, c);
} else {
self.back_input();
self.binary_mac(p, c, mac_name);
let t4 = c as usize;
let t5 = self.mem[c as usize].lh() - 1;
self.mem[t4].set_lh(t5);
self.get_x_next();
continue 'restart_again1;
}
continue 'continue_again1;
}
}
break; }
break; }
}

pub fn scan_tertiary(&mut self) {
let mut p: i32 = Default::default();
let mut c: i32 = Default::default();
let mut d: i32 = Default::default();
let mut mac_name: i32 = Default::default();
'restart_again1: loop {
if (self.cur_cmd < MIN_PRIMARY_COMMAND) || (self.cur_cmd > MAX_PRIMARY_COMMAND) {
self.bad_exp(805);
}
self.scan_secondary();
if self.cur_type == FUTURE_PEN {
self.materialize_pen();
}
'continue_again1: loop {
if self.cur_cmd <= MAX_TERTIARY_COMMAND {
if self.cur_cmd >= MIN_TERTIARY_COMMAND {
p = self.stash_cur_exp();
c = self.cur_mod;
d = self.cur_cmd;
if d == TERTIARY_SECONDARY_MACRO {
mac_name = self.cur_sym;
let t2 = c as usize;
let t3 = self.mem[c as usize].lh() + 1;
self.mem[t2].set_lh(t3);
}
self.get_x_next();
self.scan_secondary();
if d != TERTIARY_SECONDARY_MACRO {
self.do_binary(p, c);
} else {
self.back_input();
self.binary_mac(p, c, mac_name);
let t4 = c as usize;
let t5 = self.mem[c as usize].lh() - 1;
self.mem[t4].set_lh(t5);
self.get_x_next();
continue 'restart_again1;
}
continue 'continue_again1;
}
}
break; }
break; }
}

pub fn scan_expression(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut c: i32 = Default::default();
let mut d: i32 = Default::default();
let mut my_var_flag: i32 = Default::default();
let mut mac_name: i32 = Default::default();
let mut cycle_hit: bool = Default::default();
let mut x: i32 = Default::default();
let mut y: i32 = Default::default();
let mut t: i32 = Default::default();
my_var_flag = self.var_flag;
'restart_again1: loop {
if (self.cur_cmd < MIN_PRIMARY_COMMAND) || (self.cur_cmd > MAX_PRIMARY_COMMAND) {
self.bad_exp(808);
}
self.scan_tertiary();
'continue_again1: loop {
'exit_on1: {
if self.cur_cmd <= MAX_EXPRESSION_COMMAND {
if self.cur_cmd >= MIN_EXPRESSION_COMMAND {
if (self.cur_cmd != EQUALS) || (my_var_flag != ASSIGNMENT) {
p = self.stash_cur_exp();
c = self.cur_mod;
d = self.cur_cmd;
if d == EXPRESSION_TERTIARY_MACRO {
mac_name = self.cur_sym;
let t2 = c as usize;
let t3 = self.mem[c as usize].lh() + 1;
self.mem[t2].set_lh(t3);
}
if (d < AMPERSAND) || ((d == AMPERSAND) && ((self.mem[p as usize].b0() == PAIR_TYPE) || (self.mem[p as usize].b0() == PATH_TYPE))) {
cycle_hit = false;
self.unstash_cur_exp(p);
if self.cur_type == PAIR_TYPE {
p = self.new_knot();
} else {
if self.cur_type == PATH_TYPE {
p = self.cur_exp;
} else {
break 'exit_on1;
}
}
q = p;
while self.mem[q as usize].rh() != p {
q = self.mem[q as usize].rh();
}
if self.mem[p as usize].b0() != ENDPOINT {
r = self.copy_knot(p);
self.mem[q as usize].set_rh(r);
q = r;
}
self.mem[p as usize].set_b0(OPEN);
self.mem[q as usize].set_b1(OPEN);
'continue_path_again4: loop {
if self.cur_cmd == LEFT_BRACE {
t = self.scan_direction();
if t != OPEN {
self.mem[q as usize].set_b1(t);
let t9 = (q + 5) as usize;
let t10 = self.cur_exp;
self.mem[t9].set_int(t10);
if self.mem[q as usize].b0() == OPEN {
self.mem[q as usize].set_b0(t);
let t12 = (q + 3) as usize;
let t13 = self.cur_exp;
self.mem[t12].set_int(t13);
}
}
}
d = self.cur_cmd;
'finish_path_on4: {
if d == PATH_JOIN {
self.get_x_next();
'done_on14: {
if self.cur_cmd == TENSION {
self.get_x_next();
y = self.cur_cmd;
if self.cur_cmd == AT_LEAST {
self.get_x_next();
}
self.scan_primary();
if (self.cur_type != KNOWN) || (self.cur_exp < 49152) {
self.disp_err(MEM_MIN, 826);
self.help_ptr = 1;
self.help_line[0] = 827;
self.put_get_flush_error(65536);
}
if y == AT_LEAST {
self.cur_exp = -self.cur_exp;
}
let t16 = (q + 6) as usize;
let t17 = self.cur_exp;
self.mem[t16].set_int(t17);
if self.cur_cmd == AND_COMMAND {
self.get_x_next();
y = self.cur_cmd;
if self.cur_cmd == AT_LEAST {
self.get_x_next();
}
self.scan_primary();
if (self.cur_type != KNOWN) || (self.cur_exp < 49152) {
self.disp_err(MEM_MIN, 826);
self.help_ptr = 1;
self.help_line[0] = 827;
self.put_get_flush_error(65536);
}
if y == AT_LEAST {
self.cur_exp = -self.cur_exp;
}
}
y = self.cur_exp;
} else {
if self.cur_cmd == CONTROLS {
self.mem[q as usize].set_b1(EXPLICIT);
t = EXPLICIT;
self.get_x_next();
self.scan_primary();
self.known_pair();
let t20 = (q + 5) as usize;
let t21 = self.cur_x;
self.mem[t20].set_int(t21);
let t22 = (q + 6) as usize;
let t23 = self.cur_y;
self.mem[t22].set_int(t23);
if self.cur_cmd != AND_COMMAND {
x = self.mem[(q + 5) as usize].int();
y = self.mem[(q + 6) as usize].int();
} else {
self.get_x_next();
self.scan_primary();
self.known_pair();
x = self.cur_x;
y = self.cur_y;
}
} else {
self.mem[(q + 6) as usize].set_int(65536);
y = 65536;
self.back_input();
break 'done_on14;
}
}
if self.cur_cmd != PATH_JOIN {
self.missing_err(409);
self.help_ptr = 1;
self.help_line[0] = 825;
self.back_error();
}
}
} else {
if d != AMPERSAND {
break 'finish_path_on4;
}
}
self.get_x_next();
if self.cur_cmd == LEFT_BRACE {
t = self.scan_direction();
if self.mem[q as usize].b1() != EXPLICIT {
x = self.cur_exp;
} else {
t = EXPLICIT;
}
} else {
if self.mem[q as usize].b1() != EXPLICIT {
t = OPEN;
x = 0;
}
}
if self.cur_cmd == CYCLE {
cycle_hit = true;
self.get_x_next();
pp = p;
qq = p;
if d == AMPERSAND {
if p == q {
d = PATH_JOIN;
self.mem[(q + 6) as usize].set_int(65536);
y = 65536;
}
}
} else {
self.scan_tertiary();
if self.cur_type != PATH_TYPE {
pp = self.new_knot();
} else {
pp = self.cur_exp;
}
qq = pp;
while self.mem[qq as usize].rh() != pp {
qq = self.mem[qq as usize].rh();
}
if self.mem[pp as usize].b0() != ENDPOINT {
r = self.copy_knot(pp);
self.mem[qq as usize].set_rh(r);
qq = r;
}
self.mem[pp as usize].set_b0(OPEN);
self.mem[qq as usize].set_b1(OPEN);
}
if d == AMPERSAND {
if (self.mem[(q + 1) as usize].int() != self.mem[(pp + 1) as usize].int()) || (self.mem[(q + 2) as usize].int() != self.mem[(pp + 2) as usize].int()) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(828);
self.help_ptr = 3;
self.help_line[2] = 829;
self.help_line[1] = 830;
self.help_line[0] = 831;
self.put_get_error();
d = PATH_JOIN;
self.mem[(q + 6) as usize].set_int(65536);
y = 65536;
}
}
if self.mem[pp as usize].b1() == OPEN {
if (t == CURL) || (t == GIVEN) {
self.mem[pp as usize].set_b1(t);
self.mem[(pp + 5) as usize].set_int(x);
}
}
if d == AMPERSAND {
if self.mem[q as usize].b0() == OPEN {
if self.mem[q as usize].b1() == OPEN {
self.mem[q as usize].set_b0(CURL);
self.mem[(q + 3) as usize].set_int(65536);
}
}
if self.mem[pp as usize].b1() == OPEN {
if t == OPEN {
self.mem[pp as usize].set_b1(CURL);
self.mem[(pp + 5) as usize].set_int(65536);
}
}
let t40 = q as usize;
let t41 = self.mem[pp as usize].b1();
self.mem[t40].set_b1(t41);
let t42 = q as usize;
let t43 = self.mem[pp as usize].rh();
self.mem[t42].set_rh(t43);
let t44 = (q + 5) as usize;
let t45 = self.mem[(pp + 5) as usize].int();
self.mem[t44].set_int(t45);
let t46 = (q + 6) as usize;
let t47 = self.mem[(pp + 6) as usize].int();
self.mem[t46].set_int(t47);
self.free_node(pp, KNOT_NODE_SIZE);
if qq == pp {
qq = q;
}
} else {
if self.mem[q as usize].b1() == OPEN {
if (self.mem[q as usize].b0() == CURL) || (self.mem[q as usize].b0() == GIVEN) {
let t48 = q as usize;
let t49 = self.mem[q as usize].b0();
self.mem[t48].set_b1(t49);
let t50 = (q + 5) as usize;
let t51 = self.mem[(q + 3) as usize].int();
self.mem[t50].set_int(t51);
}
}
self.mem[q as usize].set_rh(pp);
self.mem[(pp + 4) as usize].set_int(y);
if t != OPEN {
self.mem[(pp + 3) as usize].set_int(x);
self.mem[pp as usize].set_b0(t);
}
}
q = qq;
if self.cur_cmd >= MIN_EXPRESSION_COMMAND {
if self.cur_cmd <= AMPERSAND {
if !cycle_hit {
continue 'continue_path_again4;
}
}
}
}
break; }
if cycle_hit {
if d == AMPERSAND {
p = q;
}
} else {
self.mem[p as usize].set_b0(ENDPOINT);
if self.mem[p as usize].b1() == OPEN {
self.mem[p as usize].set_b1(CURL);
self.mem[(p + 5) as usize].set_int(65536);
}
self.mem[q as usize].set_b1(ENDPOINT);
if self.mem[q as usize].b0() == OPEN {
self.mem[q as usize].set_b0(CURL);
self.mem[(q + 3) as usize].set_int(65536);
}
self.mem[q as usize].set_rh(p);
}
self.make_choices(p);
self.cur_type = PATH_TYPE;
self.cur_exp = p;
} else {
self.get_x_next();
self.scan_tertiary();
if d != EXPRESSION_TERTIARY_MACRO {
self.do_binary(p, c);
} else {
self.back_input();
self.binary_mac(p, c, mac_name);
let t63 = c as usize;
let t64 = self.mem[c as usize].lh() - 1;
self.mem[t63].set_lh(t64);
self.get_x_next();
continue 'restart_again1;
}
}
continue 'continue_again1;
}
}
}
}
break; }
break; }
}

pub fn scan_suffix(&mut self) {
let mut h: i32 = Default::default();
let mut t: i32 = Default::default();
let mut p: i32 = Default::default();
h = self.get_avail();
t = h;
'done_on1: {
loop {
if self.cur_cmd == LEFT_BRACKET {
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.bad_subscript();
}
if self.cur_cmd != RIGHT_BRACKET {
self.missing_err(93);
self.help_ptr = 3;
self.help_line[2] = 803;
self.help_line[1] = 802;
self.help_line[0] = 697;
self.back_error();
}
self.cur_cmd = NUMERIC_TOKEN;
self.cur_mod = self.cur_exp;
}
if self.cur_cmd == NUMERIC_TOKEN {
p = self.new_num_tok(self.cur_mod);
} else {
if (self.cur_cmd == TAG_TOKEN) || (self.cur_cmd == INTERNAL_QUANTITY) {
p = self.get_avail();
let t5 = p as usize;
let t6 = self.cur_sym;
self.mem[t5].set_lh(t6);
} else {
break 'done_on1;
}
}
self.mem[t as usize].set_rh(p);
t = p;
self.get_x_next();
}
}
self.cur_exp = self.mem[h as usize].rh();
let t8 = h as usize;
let t9 = self.avail;
self.mem[t8].set_rh(t9);
self.avail = h;
self.dyn_used = self.dyn_used - 1;
self.cur_type = TOKEN_LIST;
}

pub fn print_macro_name(&mut self, mut a: i32, mut n: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
if n != MEM_MIN {
self.slow_print(self.hash[(n - 1) as usize].rh());
} else {
p = self.mem[a as usize].lh();
if p == MEM_MIN {
self.slow_print(self.hash[(self.mem[self.mem[self.mem[a as usize].rh() as usize].lh() as usize].lh() - 1) as usize].rh());
} else {
q = p;
while self.mem[q as usize].rh() != MEM_MIN {
q = self.mem[q as usize].rh();
}
let t1 = q as usize;
let t2 = self.mem[self.mem[a as usize].rh() as usize].lh();
self.mem[t1].set_rh(t2);
self.show_token_list(p, MEM_MIN, 1000, 0);
self.mem[q as usize].set_rh(MEM_MIN);
}
}
}

pub fn print_arg(&mut self, mut q: i32, mut n: i32, mut b: i32) {
if self.mem[q as usize].rh() == (MEM_MIN + 1) {
self.print_nl(498);
} else {
if (b < (((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE)) && (b != TEXT_MACRO) {
self.print_nl(499);
} else {
self.print_nl(500);
}
}
self.print_int(n);
self.print(702);
if self.mem[q as usize].rh() == (MEM_MIN + 1) {
self.print_exp(q, 1);
} else {
self.show_token_list(q, MEM_MIN, 1000, 0);
}
}

pub fn scan_text_arg(&mut self, mut l_delim: i32, mut r_delim: i32) {
let mut balance: i32 = Default::default();
let mut p: i32 = Default::default();
self.warning_info = l_delim;
self.scanner_status = ABSORBING;
p = 3000000 - 2;
balance = 1;
self.mem[(3000000 - 2) as usize].set_rh(MEM_MIN);
'done_on1: {
loop {
self.get_next();
if l_delim == 0 {
if self.cur_cmd > COMMA {
if balance == 1 {
break 'done_on1;
} else {
if self.cur_cmd == END_GROUP {
balance = balance - 1;
}
}
} else {
if self.cur_cmd == BEGIN_GROUP {
balance = balance + 1;
}
}
} else {
if self.cur_cmd == RIGHT_DELIMITER {
if self.cur_mod == l_delim {
balance = balance - 1;
if balance == 0 {
break 'done_on1;
}
}
} else {
if self.cur_cmd == LEFT_DELIMITER {
if self.cur_mod == r_delim {
balance = balance + 1;
}
}
}
}
let t3 = self.cur_tok();
let t4 = p as usize;
self.mem[t4].set_rh(t3);
p = self.mem[p as usize].rh();
}
}
self.cur_exp = self.mem[(3000000 - 2) as usize].rh();
self.cur_type = TOKEN_LIST;
self.scanner_status = NORMAL;
}

pub fn macro_call(&mut self, mut def_ref: i32, mut arg_list: i32, mut macro_name: i32) {
let mut r: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut n: i32 = Default::default();
let mut l_delim: i32 = Default::default();
let mut r_delim: i32 = Default::default();
let mut tail: i32 = Default::default();
r = self.mem[def_ref as usize].rh();
let t1 = def_ref as usize;
let t2 = self.mem[def_ref as usize].lh() + 1;
self.mem[t1].set_lh(t2);
if arg_list == MEM_MIN {
n = 0;
} else {
n = 1;
tail = arg_list;
while self.mem[tail as usize].rh() != MEM_MIN {
n = n + 1;
tail = self.mem[tail as usize].rh();
}
}
if self.internal[(TRACING_MACROS - 1) as usize] > 0 {
self.begin_diagnostic();
self.print_ln();
self.print_macro_name(arg_list, macro_name);
if n == 3 {
self.print(664);
}
self.show_macro(def_ref, MEM_MIN, 100000);
if arg_list != MEM_MIN {
n = 0;
p = arg_list;
loop {
q = self.mem[p as usize].lh();
self.print_arg(q, n, 0);
n = n + 1;
p = self.mem[p as usize].rh();
if p == MEM_MIN { break; } }
}
self.end_diagnostic(false);
}
self.cur_cmd = COMMA + 1;
while self.mem[r as usize].lh() >= (((HASH_BASE + HASH_SIZE) + 12) + 1) {
'found_on3: {
if self.cur_cmd != COMMA {
self.get_x_next();
if self.cur_cmd != LEFT_DELIMITER {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(708);
self.print_macro_name(arg_list, macro_name);
self.help_ptr = 3;
self.help_line[2] = 709;
self.help_line[1] = 710;
self.help_line[0] = 711;
if self.mem[r as usize].lh() >= ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) {
self.cur_exp = MEM_MIN;
self.cur_type = TOKEN_LIST;
} else {
self.cur_exp = 0;
self.cur_type = KNOWN;
}
self.back_error();
self.cur_cmd = RIGHT_DELIMITER;
break 'found_on3;
}
l_delim = self.cur_sym;
r_delim = self.cur_mod;
}
if self.mem[r as usize].lh() >= (((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE) {
self.scan_text_arg(l_delim, r_delim);
} else {
self.get_x_next();
if self.mem[r as usize].lh() >= ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) {
self.scan_suffix();
} else {
self.scan_expression();
}
}
if self.cur_cmd != COMMA {
if (self.cur_cmd != RIGHT_DELIMITER) || (self.cur_mod != l_delim) {
if self.mem[self.mem[r as usize].rh() as usize].lh() >= (((HASH_BASE + HASH_SIZE) + 12) + 1) {
self.missing_err(44);
self.help_ptr = 3;
self.help_line[2] = 712;
self.help_line[1] = 713;
self.help_line[0] = 707;
self.back_error();
self.cur_cmd = COMMA;
} else {
self.missing_err(self.hash[(r_delim - 1) as usize].rh());
self.help_ptr = 2;
self.help_line[1] = 714;
self.help_line[0] = 707;
self.back_error();
}
}
}
}
p = self.get_avail();
if self.cur_type == TOKEN_LIST {
let t12 = p as usize;
let t13 = self.cur_exp;
self.mem[t12].set_lh(t13);
} else {
let t14 = self.stash_cur_exp();
let t15 = p as usize;
self.mem[t15].set_lh(t14);
}
if self.internal[(TRACING_MACROS - 1) as usize] > 0 {
self.begin_diagnostic();
self.print_arg(self.mem[p as usize].lh(), n, self.mem[r as usize].lh());
self.end_diagnostic(false);
}
if arg_list == MEM_MIN {
arg_list = p;
} else {
self.mem[tail as usize].set_rh(p);
}
tail = p;
n = n + 1;
r = self.mem[r as usize].rh();
}
if self.cur_cmd == COMMA {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(703);
self.print_macro_name(arg_list, macro_name);
self.print_char(59);
self.print_nl(704);
self.slow_print(self.hash[(r_delim - 1) as usize].rh());
self.print(300);
self.help_ptr = 3;
self.help_line[2] = 705;
self.help_line[1] = 706;
self.help_line[0] = 707;
self.error();
}
if self.mem[r as usize].lh() != GENERAL_MACRO {
if self.mem[r as usize].lh() < TEXT_MACRO {
self.get_x_next();
if self.mem[r as usize].lh() != SUFFIX_MACRO {
if (self.cur_cmd == EQUALS) || (self.cur_cmd == ASSIGNMENT) {
self.get_x_next();
}
}
}
match self.mem[r as usize].lh() {
1 => { // primary_macro
self.scan_primary();
}
2 => { // secondary_macro
self.scan_secondary();
}
3 => { // tertiary_macro
self.scan_tertiary();
}
4 => { // expr_macro
self.scan_expression();
}
5 => { // of_macro
self.scan_expression();
p = self.get_avail();
let t20 = self.stash_cur_exp();
let t21 = p as usize;
self.mem[t21].set_lh(t20);
if self.internal[(TRACING_MACROS - 1) as usize] > 0 {
self.begin_diagnostic();
self.print_arg(self.mem[p as usize].lh(), n, 0);
self.end_diagnostic(false);
}
if arg_list == MEM_MIN {
arg_list = p;
} else {
self.mem[tail as usize].set_rh(p);
}
tail = p;
n = n + 1;
if self.cur_cmd != OF_TOKEN {
self.missing_err(479);
self.print(715);
self.print_macro_name(arg_list, macro_name);
self.help_ptr = 1;
self.help_line[0] = 716;
self.back_error();
}
self.get_x_next();
self.scan_primary();
}
6 => { // suffix_macro
if self.cur_cmd != LEFT_DELIMITER {
l_delim = MEM_MIN;
} else {
l_delim = self.cur_sym;
r_delim = self.cur_mod;
self.get_x_next();
}
self.scan_suffix();
if l_delim != MEM_MIN {
if (self.cur_cmd != RIGHT_DELIMITER) || (self.cur_mod != l_delim) {
self.missing_err(self.hash[(r_delim - 1) as usize].rh());
self.help_ptr = 2;
self.help_line[1] = 714;
self.help_line[0] = 707;
self.back_error();
}
self.get_x_next();
}
}
7 => { // text_macro
self.scan_text_arg(0, 0);
}
_ => {
}
}
self.back_input();
p = self.get_avail();
if self.cur_type == TOKEN_LIST {
let t26 = p as usize;
let t27 = self.cur_exp;
self.mem[t26].set_lh(t27);
} else {
let t28 = self.stash_cur_exp();
let t29 = p as usize;
self.mem[t29].set_lh(t28);
}
if self.internal[(TRACING_MACROS - 1) as usize] > 0 {
self.begin_diagnostic();
self.print_arg(self.mem[p as usize].lh(), n, self.mem[r as usize].lh());
self.end_diagnostic(false);
}
if arg_list == MEM_MIN {
arg_list = p;
} else {
self.mem[tail as usize].set_rh(p);
}
tail = p;
n = n + 1;
}
r = self.mem[r as usize].rh();
while (self.cur_input.index_field > MAX_IN_OPEN) && (self.cur_input.loc_field == MEM_MIN) {
self.end_token_list();
}
if (self.param_ptr + n) > self.max_param_stack {
self.max_param_stack = self.param_ptr + n;
if self.max_param_stack > PARAM_SIZE {
self.overflow(686, PARAM_SIZE);
}
}
self.begin_token_list(def_ref, MACRO);
self.cur_input.name_field = macro_name;
self.cur_input.loc_field = r;
if n > 0 {
p = arg_list;
loop {
let t31 = self.param_ptr as usize;
let t32 = self.mem[p as usize].lh();
self.param_stack[t31] = t32;
self.param_ptr = self.param_ptr + 1;
p = self.mem[p as usize].rh();
if p == MEM_MIN { break; } }
self.flush_list(arg_list);
}
}

pub fn get_boolean(&mut self) {
self.get_x_next();
self.scan_expression();
if self.cur_type != BOOLEAN_TYPE {
self.disp_err(MEM_MIN, 832);
self.help_ptr = 2;
self.help_line[1] = 833;
self.help_line[0] = 834;
self.put_get_flush_error(FALSE_CODE);
self.cur_type = BOOLEAN_TYPE;
}
}

pub fn pass_text(&mut self) {
let mut l: i32 = Default::default();
self.scanner_status = SKIPPING;
l = 0;
self.warning_info = self.line;
'done_on1: {
loop {
self.get_next();
if self.cur_cmd <= FI_OR_ELSE {
if self.cur_cmd < FI_OR_ELSE {
l = l + 1;
} else {
if l == 0 {
break 'done_on1;
}
if self.cur_mod == FI_CODE {
l = l - 1;
}
}
} else {
if self.cur_cmd == STRING_TOKEN {
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
if self.str_ref[self.cur_mod as usize] > 1 {
let t2 = self.cur_mod as usize;
let t3 = self.str_ref[self.cur_mod as usize] - 1;
self.str_ref[t2] = t3;
} else {
self.flush_string(self.cur_mod);
}
}
}
}
}
}
self.scanner_status = NORMAL;
}

pub fn conditional(&mut self) {
let mut save_cond_ptr: i32 = Default::default();
let mut new_if_limit: i32 = Default::default();
let mut p: i32 = Default::default();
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
self.if_limit = IF_CODE;
self.if_line = self.line;
self.cur_if = IF_CODE;
save_cond_ptr = self.cond_ptr;
'reswitch_again1: loop {
self.get_boolean();
new_if_limit = ELSE_IF_CODE;
if self.internal[(TRACING_COMMANDS - 1) as usize] > 65536 {
self.begin_diagnostic();
if self.cur_exp == TRUE_CODE {
self.print(721);
} else {
self.print(722);
}
self.end_diagnostic(false);
}
'found_again1: loop {
self.check_colon();
'exit_on1: {
if self.cur_exp == TRUE_CODE {
self.change_if_limit(new_if_limit, save_cond_ptr);
break 'exit_on1;
}
'done_on1: {
loop {
self.pass_text();
if self.cond_ptr == save_cond_ptr {
break 'done_on1;
} else {
if self.cur_mod == FI_CODE {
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
self.cur_if = self.cur_mod;
self.if_line = self.line;
if self.cur_mod == FI_CODE {
p = self.cond_ptr;
self.if_line = self.mem[(p + 1) as usize].int();
self.cur_if = self.mem[p as usize].b1();
self.if_limit = self.mem[p as usize].b0();
self.cond_ptr = self.mem[p as usize].rh();
self.free_node(p, IF_NODE_SIZE);
} else {
if self.cur_mod == ELSE_IF_CODE {
continue 'reswitch_again1;
} else {
self.cur_exp = TRUE_CODE;
new_if_limit = FI_CODE;
self.get_x_next();
continue 'found_again1;
}
}
}
break; }
break; }
}

pub fn start_input(&mut self) {
while (self.cur_input.index_field > MAX_IN_OPEN) && (self.cur_input.loc_field == MEM_MIN) {
self.end_token_list();
}
if self.cur_input.index_field > MAX_IN_OPEN {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(757);
self.help_ptr = 3;
self.help_line[2] = 758;
self.help_line[1] = 759;
self.help_line[0] = 760;
self.error();
}
if self.cur_input.index_field <= MAX_IN_OPEN {
self.scan_file_name();
} else {
self.cur_name = 285;
self.cur_ext = 285;
self.cur_area = 285;
}
if self.cur_ext == 285 {
self.cur_ext = 747;
}
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
'done_on1: {
loop {
self.begin_file_reading();
if self.a_open_in(Stream::InputFile(self.cur_input.index_field)) {
break 'done_on1;
}
if self.cur_area == 285 {
self.pack_file_name(self.cur_name, 741, self.cur_ext);
if self.a_open_in(Stream::InputFile(self.cur_input.index_field)) {
break 'done_on1;
}
}
self.end_file_reading();
self.prompt_file_name(743, 747);
}
}
let t5 = self.a_make_name_string(Stream::InputFile(self.cur_input.index_field));
self.cur_input.name_field = t5;
let t6 = self.cur_name as usize;
self.str_ref[t6] = MAX_STR_REF;
if self.job_name == 0 {
self.job_name = self.cur_name;
self.open_log_file();
}
if (self.term_offset + (self.str_start[(self.cur_input.name_field + 1) as usize] - self.str_start[self.cur_input.name_field as usize])) > (MAX_PRINT_LINE - 2) {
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
if self.cur_input.name_field == (self.str_ptr - 1) {
self.flush_string(self.cur_input.name_field);
self.cur_input.name_field = self.cur_name;
}
self.line = 1;
if self.input_ln(Stream::InputFile(self.cur_input.index_field), false) {
}
self.firm_up_the_line();
let t7 = self.cur_input.limit_field as usize;
let t8 = (37) as u8;
self.buffer[t7] = t8;
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
}

pub fn begin_iteration(&mut self) {
let mut m: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
let mut pp: i32 = Default::default();
m = self.cur_mod;
n = self.cur_sym;
s = self.get_node(LOOP_NODE_SIZE);
'found_on1: {
if m == START_FOREVER {
self.mem[(s + 1) as usize].set_lh(MEM_MIN + 1);
p = MEM_MIN;
self.get_x_next();
break 'found_on1;
}
self.get_symbol();
p = self.get_node(TOKEN_NODE_SIZE);
let t3 = p as usize;
let t4 = self.cur_sym;
self.mem[t3].set_lh(t4);
self.mem[(p + 1) as usize].set_int(m);
self.get_x_next();
if (self.cur_cmd != EQUALS) && (self.cur_cmd != ASSIGNMENT) {
self.missing_err(61);
self.help_ptr = 3;
self.help_line[2] = 729;
self.help_line[1] = 672;
self.help_line[0] = 730;
self.back_error();
}
self.mem[(s + 1) as usize].set_lh(MEM_MIN);
q = s + 1;
self.mem[q as usize].set_rh(MEM_MIN);
'done_on1: {
loop {
self.get_x_next();
'continue_on11: {
if m != (((HASH_BASE + HASH_SIZE) + 12) + 1) {
self.scan_suffix();
} else {
if self.cur_cmd >= COLON {
if self.cur_cmd <= COMMA {
break 'continue_on11;
}
}
self.scan_expression();
if self.cur_cmd == STEP_TOKEN {
if q == (s + 1) {
if self.cur_type != KNOWN {
self.bad_for(736);
}
pp = self.get_node(PROGRESSION_NODE_SIZE);
let t12 = (pp + 1) as usize;
let t13 = self.cur_exp;
self.mem[t12].set_int(t13);
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.bad_for(737);
}
let t14 = (pp + 2) as usize;
let t15 = self.cur_exp;
self.mem[t14].set_int(t15);
if self.cur_cmd != UNTIL_TOKEN {
self.missing_err(490);
self.help_ptr = 2;
self.help_line[1] = 738;
self.help_line[0] = 739;
self.back_error();
}
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.bad_for(740);
}
let t18 = (pp + 3) as usize;
let t19 = self.cur_exp;
self.mem[t18].set_int(t19);
self.mem[(s + 1) as usize].set_lh(pp);
break 'done_on1;
}
}
self.cur_exp = self.stash_cur_exp();
}
let t21 = self.get_avail();
let t22 = q as usize;
self.mem[t22].set_rh(t21);
q = self.mem[q as usize].rh();
let t23 = q as usize;
let t24 = self.cur_exp;
self.mem[t23].set_lh(t24);
self.cur_type = VACUOUS;
}
if self.cur_cmd != COMMA { break; } }
}
}
if self.cur_cmd != COLON {
self.missing_err(58);
self.help_ptr = 3;
self.help_line[2] = 731;
self.help_line[1] = 732;
self.help_line[0] = 733;
self.back_error();
}
q = self.get_avail();
self.mem[q as usize].set_lh((HASH_BASE + HASH_SIZE) + 1);
self.scanner_status = LOOP_DEFINING;
self.warning_info = n;
let t29 = self.scan_toks(ITERATION, p, q, 0);
let t30 = s as usize;
self.mem[t30].set_lh(t29);
self.scanner_status = NORMAL;
let t31 = s as usize;
let t32 = self.loop_ptr;
self.mem[t31].set_rh(t32);
self.loop_ptr = s;
self.resume_iteration();
}

pub fn resume_iteration(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
p = self.mem[(self.loop_ptr + 1) as usize].lh();
'exit_on1: {
'not_found_on1: {
if p > (MEM_MIN + 1) {
self.cur_exp = self.mem[(p + 1) as usize].int();
if ((self.mem[(p + 2) as usize].int() > 0) && (self.cur_exp > self.mem[(p + 3) as usize].int())) || ((self.mem[(p + 2) as usize].int() < 0) && (self.cur_exp < self.mem[(p + 3) as usize].int())) {
break 'not_found_on1;
}
self.cur_type = KNOWN;
q = self.stash_cur_exp();
let t2 = (p + 1) as usize;
let t3 = self.cur_exp + self.mem[(p + 2) as usize].int();
self.mem[t2].set_int(t3);
} else {
if p < (MEM_MIN + 1) {
p = self.mem[(self.loop_ptr + 1) as usize].rh();
if p == MEM_MIN {
break 'not_found_on1;
}
let t4 = (self.loop_ptr + 1) as usize;
let t5 = self.mem[p as usize].rh();
self.mem[t4].set_rh(t5);
q = self.mem[p as usize].lh();
let t6 = p as usize;
let t7 = self.avail;
self.mem[t6].set_rh(t7);
self.avail = p;
self.dyn_used = self.dyn_used - 1;
} else {
self.begin_token_list(self.mem[self.loop_ptr as usize].lh(), FOREVER_TEXT);
break 'exit_on1;
}
}
self.begin_token_list(self.mem[self.loop_ptr as usize].lh(), LOOP_TEXT);
self.stack_argument(q);
if self.internal[(TRACING_COMMANDS - 1) as usize] > 65536 {
self.begin_diagnostic();
self.print_nl(735);
if (q != MEM_MIN) && (self.mem[q as usize].rh() == (MEM_MIN + 1)) {
self.print_exp(q, 1);
} else {
self.show_token_list(q, MEM_MIN, 50, 0);
}
self.print_char(125);
self.end_diagnostic(false);
}
break 'exit_on1;
}
self.stop_iteration();
}
}

pub fn stop_iteration(&mut self) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
p = self.mem[(self.loop_ptr + 1) as usize].lh();
if p > (MEM_MIN + 1) {
self.free_node(p, PROGRESSION_NODE_SIZE);
} else {
if p < (MEM_MIN + 1) {
q = self.mem[(self.loop_ptr + 1) as usize].rh();
while q != MEM_MIN {
p = self.mem[q as usize].lh();
if p != MEM_MIN {
if self.mem[p as usize].rh() == (MEM_MIN + 1) {
self.recycle_value(p);
self.free_node(p, VALUE_NODE_SIZE);
} else {
self.flush_token_list(p);
}
}
p = q;
q = self.mem[q as usize].rh();
let t1 = p as usize;
let t2 = self.avail;
self.mem[t1].set_rh(t2);
self.avail = p;
self.dyn_used = self.dyn_used - 1;
}
}
}
p = self.loop_ptr;
self.loop_ptr = self.mem[p as usize].rh();
self.flush_token_list(self.mem[p as usize].lh());
self.free_node(p, LOOP_NODE_SIZE);
}

pub fn expand(&mut self) {
let mut p: i32 = Default::default();
let mut k: i32 = Default::default();
let mut j: i32 = Default::default();
if self.internal[(TRACING_COMMANDS - 1) as usize] > 65536 {
if self.cur_cmd != DEFINED_MACRO {
self.show_cmd_mod(self.cur_cmd, self.cur_mod);
}
}
match self.cur_cmd {
1 => { // if_test
self.conditional();
}
2 => { // fi_or_else
if self.cur_mod > self.if_limit {
if self.if_limit == IF_CODE {
self.missing_err(58);
self.back_input();
self.cur_sym = (HASH_BASE + HASH_SIZE) + 5;
self.ins_error();
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(723);
self.print_cmd_mod(FI_OR_ELSE, self.cur_mod);
self.help_ptr = 1;
self.help_line[0] = 724;
self.error();
}
} else {
while self.cur_mod != FI_CODE {
self.pass_text();
}
p = self.cond_ptr;
self.if_line = self.mem[(p + 1) as usize].int();
self.cur_if = self.mem[p as usize].b1();
self.if_limit = self.mem[p as usize].b0();
self.cond_ptr = self.mem[p as usize].rh();
self.free_node(p, IF_NODE_SIZE);
}
}
3 => { // input
if self.cur_mod > 0 {
self.force_eof = true;
} else {
self.start_input();
}
}
4 => { // iteration
if self.cur_mod == END_FOR {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(687);
self.help_ptr = 2;
self.help_line[1] = 688;
self.help_line[0] = 689;
self.error();
} else {
self.begin_iteration();
}
}
5 => { // repeat_loop
while (self.cur_input.index_field > MAX_IN_OPEN) && (self.cur_input.loc_field == MEM_MIN) {
self.end_token_list();
}
if self.loop_ptr == MEM_MIN {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(691);
self.help_ptr = 2;
self.help_line[1] = 692;
self.help_line[0] = 693;
self.error();
} else {
self.resume_iteration();
}
}
6 => { // exit_test
self.get_boolean();
if self.internal[(TRACING_COMMANDS - 1) as usize] > 65536 {
self.show_cmd_mod(NULLARY, self.cur_exp);
}
if self.cur_exp == TRUE_CODE {
if self.loop_ptr == MEM_MIN {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(694);
self.help_ptr = 1;
self.help_line[0] = 695;
if self.cur_cmd == SEMICOLON {
self.error();
} else {
self.back_error();
}
} else {
p = MEM_MIN;
loop {
if self.cur_input.index_field <= MAX_IN_OPEN {
self.end_file_reading();
} else {
if self.cur_input.index_field <= LOOP_TEXT {
p = self.cur_input.start_field;
}
self.end_token_list();
}
if p != MEM_MIN { break; } }
if p != self.mem[self.loop_ptr as usize].lh() {
self.fatal_error(698);
}
self.stop_iteration();
}
} else {
if self.cur_cmd != SEMICOLON {
self.missing_err(59);
self.help_ptr = 2;
self.help_line[1] = 696;
self.help_line[0] = 697;
self.back_error();
}
}
}
7 => { // relax
}
9 => { // expand_after
self.get_next();
p = self.cur_tok();
self.get_next();
if self.cur_cmd < MIN_COMMAND {
self.expand();
} else {
self.back_input();
}
self.begin_token_list(p, BACKED_UP);
}
8 => { // scan_tokens
self.get_x_next();
self.scan_primary();
if self.cur_type != STRING_TYPE {
self.disp_err(MEM_MIN, 699);
self.help_ptr = 2;
self.help_line[1] = 700;
self.help_line[0] = 701;
self.put_get_flush_error(0);
} else {
self.back_input();
if (self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]) > 0 {
self.begin_file_reading();
self.cur_input.name_field = 2;
k = self.first + (self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]);
if k >= self.max_buf_stack {
if k >= BUF_SIZE {
self.max_buf_stack = BUF_SIZE;
self.overflow(256, BUF_SIZE);
}
self.max_buf_stack = k + 1;
}
j = self.str_start[self.cur_exp as usize];
self.cur_input.limit_field = k;
while self.first < self.cur_input.limit_field {
let t11 = self.first as usize;
let t12 = self.str_pool[j as usize];
self.buffer[t11] = t12;
j = j + 1;
self.first = self.first + 1;
}
let t13 = self.cur_input.limit_field as usize;
let t14 = (37) as u8;
self.buffer[t13] = t14;
self.first = self.cur_input.limit_field + 1;
self.cur_input.loc_field = self.cur_input.start_field;
self.flush_cur_exp(0);
}
}
}
10 => { // defined_macro
self.macro_call(self.cur_mod, MEM_MIN, self.cur_sym);
}
_ => {
}
}
}

pub fn stack_argument(&mut self, mut p: i32) {
if self.param_ptr == self.max_param_stack {
self.max_param_stack = self.max_param_stack + 1;
if self.max_param_stack > PARAM_SIZE {
self.overflow(686, PARAM_SIZE);
}
}
let t1 = self.param_ptr as usize;
self.param_stack[t1] = p;
self.param_ptr = self.param_ptr + 1;
}

pub fn change_if_limit(&mut self, mut l: i32, mut p: i32) {
let mut q: i32 = Default::default();
'exit_on1: {
if p == self.cond_ptr {
self.if_limit = l;
} else {
q = self.cond_ptr;
loop {
if q == MEM_MIN {
self.confusion(717);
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

pub fn check_colon(&mut self) {
if self.cur_cmd != COLON {
self.missing_err(58);
self.help_ptr = 2;
self.help_line[1] = 720;
self.help_line[0] = 697;
self.back_error();
}
}

pub fn bad_for(&mut self, mut s: i32) {
self.disp_err(MEM_MIN, 725);
self.print(s);
self.print(307);
self.help_ptr = 4;
self.help_line[3] = 726;
self.help_line[2] = 727;
self.help_line[1] = 728;
self.help_line[0] = 309;
self.put_get_flush_error(0);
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
if (c == 62) || (c == 58) {
self.area_delimiter = self.pool_ptr;
self.ext_delimiter = 0;
} else {
if (c == 46) && (self.ext_delimiter == 0) {
self.ext_delimiter = self.pool_ptr;
}
}
if (self.pool_ptr + 1) > self.max_pool_ptr {
if (self.pool_ptr + 1) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = self.pool_ptr + 1;
}
let t1 = self.pool_ptr as usize;
let t2 = (c) as u8;
self.str_pool[t1] = t2;
self.pool_ptr = self.pool_ptr + 1;
result = true;
}
result }

pub fn end_name(&mut self) {
if (self.str_ptr + 3) > self.max_str_ptr {
if (self.str_ptr + 3) > MAX_STRINGS {
self.overflow(258, MAX_STRINGS - self.init_str_ptr);
}
self.max_str_ptr = self.str_ptr + 3;
}
if self.area_delimiter == 0 {
self.cur_area = 285;
} else {
self.cur_area = self.str_ptr;
self.str_ptr = self.str_ptr + 1;
let t1 = self.str_ptr as usize;
let t2 = self.area_delimiter + 1;
self.str_start[t1] = t2;
}
if self.ext_delimiter == 0 {
self.cur_ext = 285;
self.cur_name = self.make_string();
} else {
self.cur_name = self.str_ptr;
self.str_ptr = self.str_ptr + 1;
let t3 = self.str_ptr as usize;
let t4 = self.ext_delimiter;
self.str_start[t3] = t4;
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
if ((((n + b) - a) + 1) + BASE_EXT_LENGTH) > FILE_NAME_SIZE {
b = (((a + FILE_NAME_SIZE) - n) - 1) - BASE_EXT_LENGTH;
}
k = 0;
for t1 in 1..=n { j = t1;
c = i32::from(self.xord[usize::from(self.mf_base_default[(j - 1) as usize])]);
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
for t7 in (BASE_DEFAULT_LENGTH - BASE_EXT_LENGTH) + 1..=BASE_DEFAULT_LENGTH { j = t7;
c = i32::from(self.xord[usize::from(self.mf_base_default[(j - 1) as usize])]);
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
if ((self.pool_ptr + self.name_length) > POOL_SIZE) || (self.str_ptr == MAX_STRINGS) {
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
result = self.make_name_string();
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
self.begin_name();
while i32::from(self.buffer[self.cur_input.loc_field as usize]) == 32 {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
'done_on1: {
loop {
if (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 59) || (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 37) {
break 'done_on1;
}
if !self.more_name(i32::from(self.buffer[self.cur_input.loc_field as usize])) {
break 'done_on1;
}
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
}
self.end_name();
}

pub fn pack_job_name(&mut self, mut s: i32) {
self.cur_area = 285;
self.cur_ext = s;
self.cur_name = self.job_name;
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
}

pub fn prompt_file_name(&mut self, mut s: i32, mut e: i32) {
let mut k: i32 = Default::default();
if self.interaction == SCROLL_MODE {
}
if s == 743 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(744);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(745);
}
self.print_file_name(self.cur_name, self.cur_area, self.cur_ext);
self.print(746);
if e == 747 {
self.show_context();
}
self.print_nl(748);
self.print(s);
if self.interaction < SCROLL_MODE {
self.fatal_error(749);
}
self.print(750);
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
if self.cur_ext == 285 {
self.cur_ext = e;
}
self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
}

pub fn bad_exp(&mut self, mut s: i32) {
let mut save_flag: i32 = Default::default();
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(s);
self.print(770);
self.print_cmd_mod(self.cur_cmd, self.cur_mod);
self.print_char(39);
self.help_ptr = 4;
self.help_line[3] = 771;
self.help_line[2] = 772;
self.help_line[1] = 773;
self.help_line[0] = 774;
self.back_input();
self.cur_sym = 0;
self.cur_cmd = NUMERIC_TOKEN;
self.cur_mod = 0;
self.ins_error();
save_flag = self.var_flag;
self.var_flag = 0;
self.get_x_next();
self.var_flag = save_flag;
}

pub fn stash_in(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let t1 = p as usize;
let t2 = self.cur_type;
self.mem[t1].set_b0(t2);
if self.cur_type == KNOWN {
let t3 = (p + 1) as usize;
let t4 = self.cur_exp;
self.mem[t3].set_int(t4);
} else {
if self.cur_type == INDEPENDENT {
q = self.single_dependency(self.cur_exp);
if q == self.dep_final {
self.mem[p as usize].set_b0(KNOWN);
self.mem[(p + 1) as usize].set_int(0);
self.free_node(q, DEP_NODE_SIZE);
} else {
self.mem[p as usize].set_b0(DEPENDENT);
self.new_dep(p, q);
}
self.recycle_value(self.cur_exp);
} else {
let t8 = (p + 1) as usize;
let t9 = self.mem[(self.cur_exp + 1) as usize];
self.mem[t8] = t9;
let t10 = self.mem[(p + 1) as usize].lh() as usize;
self.mem[t10].set_rh(p);
}
self.free_node(self.cur_exp, VALUE_NODE_SIZE);
}
self.cur_type = VACUOUS;
}

pub fn back_expr(&mut self) {
let mut p: i32 = Default::default();
p = self.stash_cur_exp();
self.mem[p as usize].set_rh(MEM_MIN);
self.begin_token_list(p, BACKED_UP);
}

pub fn bad_subscript(&mut self) {
self.disp_err(MEM_MIN, 786);
self.help_ptr = 3;
self.help_line[2] = 787;
self.help_line[1] = 788;
self.help_line[0] = 789;
self.flush_error(0);
}

pub fn obliterated(&mut self, mut q: i32) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(790);
self.show_token_list(q, MEM_MIN, 1000, 0);
self.print(791);
self.help_ptr = 5;
self.help_line[4] = 792;
self.help_line[3] = 793;
self.help_line[2] = 794;
self.help_line[1] = 795;
self.help_line[0] = 796;
}

pub fn binary_mac(&mut self, mut p: i32, mut c: i32, mut n: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = self.get_avail();
r = self.get_avail();
self.mem[q as usize].set_rh(r);
self.mem[q as usize].set_lh(p);
let t3 = self.stash_cur_exp();
let t4 = r as usize;
self.mem[t4].set_lh(t3);
self.macro_call(c, q, n);
}

pub fn materialize_pen(&mut self) {
let mut a_minus_b: i32 = Default::default();
let mut a_plus_b: i32 = Default::default();
let mut major_axis: i32 = Default::default();
let mut minor_axis: i32 = Default::default();
let mut theta: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.cur_exp;
'common_ending_on1: {
if self.mem[q as usize].b0() == ENDPOINT {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(806);
self.help_ptr = 2;
self.help_line[1] = 807;
self.help_line[0] = 575;
self.put_get_error();
self.cur_exp = MEM_MIN + 3;
break 'common_ending_on1;
} else {
if self.mem[q as usize].b0() == OPEN {
self.tx = self.mem[(q + 1) as usize].int();
self.ty = self.mem[(q + 2) as usize].int();
self.txx = self.mem[(q + 3) as usize].int() - self.tx;
self.tyx = self.mem[(q + 4) as usize].int() - self.ty;
self.txy = self.mem[(q + 5) as usize].int() - self.tx;
self.tyy = self.mem[(q + 6) as usize].int() - self.ty;
a_minus_b = self.pyth_add(self.txx - self.tyy, self.tyx + self.txy);
a_plus_b = self.pyth_add(self.txx + self.tyy, self.tyx - self.txy);
major_axis = (a_minus_b + a_plus_b) / 2;
minor_axis = (a_plus_b - a_minus_b).abs() / 2;
if major_axis == minor_axis {
theta = 0;
} else {
theta = (self.n_arg(self.txx - self.tyy, self.tyx + self.txy) + self.n_arg(self.txx + self.tyy, self.tyx - self.txy)) / 2;
}
self.free_node(q, KNOT_NODE_SIZE);
q = self.make_ellipse(major_axis, minor_axis, theta);
if (self.tx != 0) || (self.ty != 0) {
p = q;
loop {
let t4 = (p + 1) as usize;
let t5 = self.mem[(p + 1) as usize].int() + self.tx;
self.mem[t4].set_int(t5);
let t6 = (p + 2) as usize;
let t7 = self.mem[(p + 2) as usize].int() + self.ty;
self.mem[t6].set_int(t7);
p = self.mem[p as usize].rh();
if p == q { break; } }
}
}
}
self.cur_exp = self.make_pen(q);
}
self.toss_knot_list(q);
self.cur_type = PEN_TYPE;
}

pub fn known_pair(&mut self) {
let mut p: i32 = Default::default();
if self.cur_type != PAIR_TYPE {
self.disp_err(MEM_MIN, 809);
self.help_ptr = 5;
self.help_line[4] = 810;
self.help_line[3] = 811;
self.help_line[2] = 812;
self.help_line[1] = 813;
self.help_line[0] = 814;
self.put_get_flush_error(0);
self.cur_x = 0;
self.cur_y = 0;
} else {
p = self.mem[(self.cur_exp + 1) as usize].int();
if self.mem[p as usize].b0() == KNOWN {
self.cur_x = self.mem[(p + 1) as usize].int();
} else {
self.disp_err(p, 815);
self.help_ptr = 5;
self.help_line[4] = 816;
self.help_line[3] = 811;
self.help_line[2] = 812;
self.help_line[1] = 813;
self.help_line[0] = 814;
self.put_get_error();
self.recycle_value(p);
self.cur_x = 0;
}
if self.mem[(p + 2) as usize].b0() == KNOWN {
self.cur_y = self.mem[((p + 2) + 1) as usize].int();
} else {
self.disp_err(p + 2, 817);
self.help_ptr = 5;
self.help_line[4] = 818;
self.help_line[3] = 811;
self.help_line[2] = 812;
self.help_line[1] = 813;
self.help_line[0] = 814;
self.put_get_error();
self.recycle_value(p + 2);
self.cur_y = 0;
}
self.flush_cur_exp(0);
}
}

pub fn new_knot(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
q = self.get_node(KNOT_NODE_SIZE);
self.mem[q as usize].set_b0(ENDPOINT);
self.mem[q as usize].set_b1(ENDPOINT);
self.mem[q as usize].set_rh(q);
self.known_pair();
let t4 = (q + 1) as usize;
let t5 = self.cur_x;
self.mem[t4].set_int(t5);
let t6 = (q + 2) as usize;
let t7 = self.cur_y;
self.mem[t6].set_int(t7);
result = q;
result }

pub fn scan_direction(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut t: i32 = Default::default();
let mut x: i32 = Default::default();
self.get_x_next();
if self.cur_cmd == CURL_COMMAND {
self.get_x_next();
self.scan_expression();
if (self.cur_type != KNOWN) || (self.cur_exp < 0) {
self.disp_err(MEM_MIN, 821);
self.help_ptr = 1;
self.help_line[0] = 822;
self.put_get_flush_error(65536);
}
t = CURL;
} else {
self.scan_expression();
if self.cur_type > PAIR_TYPE {
if self.cur_type != KNOWN {
self.disp_err(MEM_MIN, 815);
self.help_ptr = 5;
self.help_line[4] = 816;
self.help_line[3] = 811;
self.help_line[2] = 812;
self.help_line[1] = 813;
self.help_line[0] = 814;
self.put_get_flush_error(0);
}
x = self.cur_exp;
if self.cur_cmd != COMMA {
self.missing_err(44);
self.help_ptr = 2;
self.help_line[1] = 823;
self.help_line[0] = 824;
self.back_error();
}
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.disp_err(MEM_MIN, 817);
self.help_ptr = 5;
self.help_line[4] = 818;
self.help_line[3] = 811;
self.help_line[2] = 812;
self.help_line[1] = 813;
self.help_line[0] = 814;
self.put_get_flush_error(0);
}
self.cur_y = self.cur_exp;
self.cur_x = x;
} else {
self.known_pair();
}
if (self.cur_x == 0) && (self.cur_y == 0) {
t = OPEN;
} else {
t = GIVEN;
self.cur_exp = self.n_arg(self.cur_x, self.cur_y);
}
}
if self.cur_cmd != RIGHT_BRACE {
self.missing_err(125);
self.help_ptr = 3;
self.help_line[2] = 819;
self.help_line[1] = 820;
self.help_line[0] = 697;
self.back_error();
}
self.get_x_next();
result = t;
result }

pub fn do_nullary(&mut self, mut c: i32) {
let mut k: i32 = Default::default();
if self.arith_error {
self.clear_arith();
}
if self.internal[(TRACING_COMMANDS - 1) as usize] > 131072 {
self.show_cmd_mod(NULLARY, c);
}
match c {
30 | 31 => { // true_code, false_code
self.cur_type = BOOLEAN_TYPE;
self.cur_exp = c;
}
32 => { // null_picture_code
self.cur_type = PICTURE_TYPE;
self.cur_exp = self.get_node(EDGE_HEADER_SIZE);
self.init_edges(self.cur_exp);
}
33 => { // null_pen_code
self.cur_type = PEN_TYPE;
self.cur_exp = MEM_MIN + 3;
}
37 => { // normal_deviate
self.cur_type = KNOWN;
self.cur_exp = self.norm_rand();
}
36 => { // pen_circle
self.cur_type = FUTURE_PEN;
self.cur_exp = self.get_node(KNOT_NODE_SIZE);
let t1 = self.cur_exp as usize;
self.mem[t1].set_b0(OPEN);
let t2 = self.cur_exp as usize;
self.mem[t2].set_b1(OPEN);
let t3 = self.cur_exp as usize;
let t4 = self.cur_exp;
self.mem[t3].set_rh(t4);
let t5 = (self.cur_exp + 1) as usize;
self.mem[t5].set_int(0);
let t6 = (self.cur_exp + 2) as usize;
self.mem[t6].set_int(0);
let t7 = (self.cur_exp + 3) as usize;
self.mem[t7].set_int(65536);
let t8 = (self.cur_exp + 4) as usize;
self.mem[t8].set_int(0);
let t9 = (self.cur_exp + 5) as usize;
self.mem[t9].set_int(0);
let t10 = (self.cur_exp + 6) as usize;
self.mem[t10].set_int(65536);
}
34 => { // job_name_op
if self.job_name == 0 {
self.open_log_file();
}
self.cur_type = STRING_TYPE;
self.cur_exp = self.job_name;
}
35 => { // read_string_op
if self.interaction <= NONSTOP_MODE {
self.fatal_error(835);
}
self.begin_file_reading();
self.cur_input.name_field = 1;
self.print(285);
self.term_input();
if ((self.pool_ptr + self.last) - self.cur_input.start_field) > self.max_pool_ptr {
if ((self.pool_ptr + self.last) - self.cur_input.start_field) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = (self.pool_ptr + self.last) - self.cur_input.start_field;
}
for t11 in self.cur_input.start_field..=self.last - 1 { k = t11;
let t12 = self.pool_ptr as usize;
let t13 = self.buffer[k as usize];
self.str_pool[t12] = t13;
self.pool_ptr = self.pool_ptr + 1;
}
self.end_file_reading();
self.cur_type = STRING_TYPE;
self.cur_exp = self.make_string();
}
_ => {
}
}
if self.arith_error {
self.clear_arith();
}
}

pub fn nice_pair(&mut self, mut p: i32, mut t: i32) -> bool {
let mut result: bool = Default::default();
'exit_on1: {
if t == PAIR_TYPE {
p = self.mem[(p + 1) as usize].int();
if self.mem[p as usize].b0() == KNOWN {
if self.mem[(p + 2) as usize].b0() == KNOWN {
result = true;
break 'exit_on1;
}
}
}
result = false;
}
result }

pub fn print_known_or_unknown_type(&mut self, mut t: i32, mut v: i32) {
self.print_char(40);
if t < DEPENDENT {
if t != PAIR_TYPE {
self.print_type(t);
} else {
if self.nice_pair(v, PAIR_TYPE) {
self.print(337);
} else {
self.print(836);
}
}
} else {
self.print(837);
}
self.print_char(41);
}

pub fn bad_unary(&mut self, mut c: i32) {
self.disp_err(MEM_MIN, 838);
self.print_op(c);
self.print_known_or_unknown_type(self.cur_type, self.cur_exp);
self.help_ptr = 3;
self.help_line[2] = 839;
self.help_line[1] = 840;
self.help_line[0] = 841;
self.put_get_error();
}

pub fn negate_dep_list(&mut self, mut p: i32) {
'exit_on1: {
loop {
let t2 = (p + 1) as usize;
let t3 = -self.mem[(p + 1) as usize].int();
self.mem[t2].set_int(t3);
if self.mem[p as usize].lh() == MEM_MIN {
break 'exit_on1;
}
p = self.mem[p as usize].rh();
}
}
}

pub fn pair_to_path(&mut self) {
self.cur_exp = self.new_knot();
self.cur_type = PATH_TYPE;
}

pub fn take_part(&mut self, mut c: i32) {
let mut p: i32 = Default::default();
p = self.mem[(self.cur_exp + 1) as usize].int();
self.mem[(((((MEM_MIN + 3) + 10) + 2) + 2) + 1) as usize].set_int(p);
let t2 = ((((MEM_MIN + 3) + 10) + 2) + 2) as usize;
let t3 = self.cur_type;
self.mem[t2].set_b0(t3);
self.mem[p as usize].set_rh((((MEM_MIN + 3) + 10) + 2) + 2);
self.free_node(self.cur_exp, VALUE_NODE_SIZE);
self.make_exp_copy(p + (2 * (c - X_PART)));
self.recycle_value((((MEM_MIN + 3) + 10) + 2) + 2);
}

pub fn str_to_num(&mut self, mut c: i32) {
let mut n: i32 = Default::default();
let mut m: i32 = Default::default();
let mut k: i32 = Default::default();
let mut b: i32 = Default::default();
let mut bad_char: bool = Default::default();
if c == ASCII_OP {
if (self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]) == 0 {
n = -1;
} else {
n = i32::from(self.str_pool[self.str_start[self.cur_exp as usize] as usize]);
}
} else {
if c == OCT_OP {
b = 8;
} else {
b = 16;
}
n = 0;
bad_char = false;
for t1 in self.str_start[self.cur_exp as usize]..=self.str_start[(self.cur_exp + 1) as usize] - 1 { k = t1;
m = i32::from(self.str_pool[k as usize]);
if (m >= 48) && (m <= 57) {
m = m - 48;
} else {
if (m >= 65) && (m <= 70) {
m = (m - 65) + 10;
} else {
if (m >= 97) && (m <= 102) {
m = (m - 97) + 10;
} else {
bad_char = true;
m = 0;
}
}
}
if m >= b {
bad_char = true;
m = 0;
}
if n < (32768 / b) {
n = (n * b) + m;
} else {
n = 32767;
}
}
if bad_char {
self.disp_err(MEM_MIN, 843);
if c == OCT_OP {
self.help_ptr = 1;
self.help_line[0] = 844;
} else {
self.help_ptr = 1;
self.help_line[0] = 845;
}
self.put_get_error();
}
if n > 4095 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(846);
self.print_int(n);
self.print_char(41);
self.help_ptr = 1;
self.help_line[0] = 847;
self.put_get_error();
}
}
self.flush_cur_exp(n * 65536);
}

pub fn path_length(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
p = self.cur_exp;
if self.mem[p as usize].b0() == ENDPOINT {
n = -65536;
} else {
n = 0;
}
loop {
p = self.mem[p as usize].rh();
n = n + 65536;
if p == self.cur_exp { break; } }
result = n;
result }

pub fn test_known(&mut self, mut c: i32) {
let mut b: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
b = FALSE_CODE;
match self.cur_type {
1 | 2 | 4 | 6 | 8 | 9 | 11 | 16 => { // vacuous, boolean_type, string_type, pen_type, future_pen, path_type, picture_type, known
b = TRUE_CODE;
}
13 | 14 => { // transform_type, pair_type
p = self.mem[(self.cur_exp + 1) as usize].int();
q = p + self.big_node_size[(self.cur_type - TRANSFORM_TYPE) as usize];
'done_on1: {
loop {
q = q - 2;
if self.mem[q as usize].b0() != KNOWN {
break 'done_on1;
}
if q == p { break; } }
b = TRUE_CODE;
}
}
_ => {
}
}
if c == KNOWN_OP {
self.flush_cur_exp(b);
} else {
self.flush_cur_exp((TRUE_CODE + FALSE_CODE) - b);
}
self.cur_type = BOOLEAN_TYPE;
}

pub fn do_unary(&mut self, mut c: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut x: i32 = Default::default();
if self.arith_error {
self.clear_arith();
}
if self.internal[(TRACING_COMMANDS - 1) as usize] > 131072 {
self.begin_diagnostic();
self.print_nl(123);
self.print_op(c);
self.print_char(40);
self.print_exp(MEM_MIN, 0);
self.print(842);
self.end_diagnostic(false);
}
match c {
69 => { // plus
if self.cur_type < PAIR_TYPE {
if self.cur_type != PICTURE_TYPE {
self.bad_unary(PLUS);
}
}
}
70 => { // minus
match self.cur_type {
14 | 19 => { // pair_type, independent
q = self.cur_exp;
self.make_exp_copy(q);
if self.cur_type == DEPENDENT {
self.negate_dep_list(self.mem[(self.cur_exp + 1) as usize].rh());
} else {
if self.cur_type == PAIR_TYPE {
p = self.mem[(self.cur_exp + 1) as usize].int();
if self.mem[p as usize].b0() == KNOWN {
let t1 = (p + 1) as usize;
let t2 = -self.mem[(p + 1) as usize].int();
self.mem[t1].set_int(t2);
} else {
self.negate_dep_list(self.mem[(p + 1) as usize].rh());
}
if self.mem[(p + 2) as usize].b0() == KNOWN {
let t3 = ((p + 2) + 1) as usize;
let t4 = -self.mem[((p + 2) + 1) as usize].int();
self.mem[t3].set_int(t4);
} else {
self.negate_dep_list(self.mem[((p + 2) + 1) as usize].rh());
}
}
}
self.recycle_value(q);
self.free_node(q, VALUE_NODE_SIZE);
}
17 | 18 => { // dependent, proto_dependent
self.negate_dep_list(self.mem[(self.cur_exp + 1) as usize].rh());
}
16 => { // known
self.cur_exp = -self.cur_exp;
}
11 => { // picture_type
self.negate_edges(self.cur_exp);
}
_ => {
self.bad_unary(MINUS);
}
}
}
41 => { // not_op
if self.cur_type != BOOLEAN_TYPE {
self.bad_unary(NOT_OP);
} else {
self.cur_exp = (TRUE_CODE + FALSE_CODE) - self.cur_exp;
}
}
59 | 60 | 61 | 62 | 63 | 64 | 65 | 38 | 66 => { // sqrt_op, m_exp_op, m_log_op, sin_d_op, cos_d_op, floor_op, uniform_deviate, odd_op, char_exists_op
if self.cur_type != KNOWN {
self.bad_unary(c);
} else {
match c {
59 => { // sqrt_op
self.cur_exp = self.square_rt(self.cur_exp);
}
60 => { // m_exp_op
self.cur_exp = self.m_exp(self.cur_exp);
}
61 => { // m_log_op
self.cur_exp = self.m_log(self.cur_exp);
}
62 | 63 => { // sin_d_op, cos_d_op
self.n_sin_cos((self.cur_exp % 23592960) * 16);
if c == SIN_D_OP {
self.cur_exp = self.round_fraction(self.n_sin);
} else {
self.cur_exp = self.round_fraction(self.n_cos);
}
}
64 => { // floor_op
self.cur_exp = self.floor_scaled(self.cur_exp);
}
65 => { // uniform_deviate
self.cur_exp = self.unif_rand(self.cur_exp);
}
38 => { // odd_op
if (self.round_unscaled(self.cur_exp) & 1 != 0) {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
self.cur_type = BOOLEAN_TYPE;
}
66 => { // char_exists_op
self.cur_exp = self.round_unscaled(self.cur_exp) % 256;
if self.cur_exp < 0 {
self.cur_exp = self.cur_exp + 256;
}
if self.char_exists[self.cur_exp as usize] {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
self.cur_type = BOOLEAN_TYPE;
}
_ => {
}
}
}
}
67 => { // angle_op
if self.nice_pair(self.cur_exp, self.cur_type) {
p = self.mem[(self.cur_exp + 1) as usize].int();
x = self.n_arg(self.mem[(p + 1) as usize].int(), self.mem[((p + 2) + 1) as usize].int());
if x >= 0 {
self.flush_cur_exp((x + 8) / 16);
} else {
self.flush_cur_exp(-(((-x) + 8) / 16));
}
} else {
self.bad_unary(ANGLE_OP);
}
}
53 | 54 => { // x_part, y_part
if (self.cur_type <= PAIR_TYPE) && (self.cur_type >= TRANSFORM_TYPE) {
self.take_part(c);
} else {
self.bad_unary(c);
}
}
55 | 56 | 57 | 58 => { // xx_part, xy_part, yx_part, yy_part
if self.cur_type == TRANSFORM_TYPE {
self.take_part(c);
} else {
self.bad_unary(c);
}
}
50 => { // char_op
if self.cur_type != KNOWN {
self.bad_unary(CHAR_OP);
} else {
self.cur_exp = self.round_unscaled(self.cur_exp) % 256;
self.cur_type = STRING_TYPE;
if self.cur_exp < 0 {
self.cur_exp = self.cur_exp + 256;
}
if (self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]) != 1 {
if (self.pool_ptr + 1) > self.max_pool_ptr {
if (self.pool_ptr + 1) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = self.pool_ptr + 1;
}
let t5 = self.pool_ptr as usize;
let t6 = (self.cur_exp) as u8;
self.str_pool[t5] = t6;
self.pool_ptr = self.pool_ptr + 1;
self.cur_exp = self.make_string();
}
}
}
42 => { // decimal
if self.cur_type != KNOWN {
self.bad_unary(DECIMAL);
} else {
self.old_setting = self.selector;
self.selector = NEW_STRING;
self.print_scaled(self.cur_exp);
self.cur_exp = self.make_string();
self.selector = self.old_setting;
self.cur_type = STRING_TYPE;
}
}
47 | 48 | 49 => { // oct_op, hex_op, ascii_op
if self.cur_type != STRING_TYPE {
self.bad_unary(c);
} else {
self.str_to_num(c);
}
}
51 => { // length_op
if self.cur_type == STRING_TYPE {
self.flush_cur_exp((self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]) * 65536);
} else {
if self.cur_type == PATH_TYPE {
{ let t7 = self.path_length(); self.flush_cur_exp(t7) };
} else {
if self.cur_type == KNOWN {
self.cur_exp = self.cur_exp.abs();
} else {
if self.nice_pair(self.cur_exp, self.cur_type) {
{ let t8 = self.pyth_add(self.mem[(self.mem[(self.cur_exp + 1) as usize].int() + 1) as usize].int(), self.mem[((self.mem[(self.cur_exp + 1) as usize].int() + 2) + 1) as usize].int()); self.flush_cur_exp(t8) };
} else {
self.bad_unary(c);
}
}
}
}
}
52 => { // turning_op
if self.cur_type == PAIR_TYPE {
self.flush_cur_exp(0);
} else {
if self.cur_type != PATH_TYPE {
self.bad_unary(TURNING_OP);
} else {
if self.mem[self.cur_exp as usize].b0() == ENDPOINT {
self.flush_cur_exp(0);
} else {
self.cur_pen = MEM_MIN + 3;
self.cur_path_type = CONTOUR_CODE;
self.cur_exp = self.make_spec(self.cur_exp, ((268435456 - 32768) - 1) - 2147483647, 0);
self.flush_cur_exp(self.turning_number * 65536);
}
}
}
}
2 => { // boolean_type
if (self.cur_type >= BOOLEAN_TYPE) && (self.cur_type <= UNKNOWN_BOOLEAN) {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
4 => { // string_type
if (self.cur_type >= STRING_TYPE) && (self.cur_type <= UNKNOWN_STRING) {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
6 => { // pen_type
if (self.cur_type >= PEN_TYPE) && (self.cur_type <= FUTURE_PEN) {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
9 => { // path_type
if (self.cur_type >= PATH_TYPE) && (self.cur_type <= UNKNOWN_PATH) {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
11 => { // picture_type
if (self.cur_type >= PICTURE_TYPE) && (self.cur_type <= UNKNOWN_PICTURE) {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
13 | 14 => { // transform_type, pair_type
if self.cur_type == c {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
15 => { // numeric_type
if (self.cur_type >= KNOWN) && (self.cur_type <= INDEPENDENT) {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
self.cur_type = BOOLEAN_TYPE;
}
39 | 40 => { // known_op, unknown_op
self.test_known(c);
}
68 => { // cycle_op
if self.cur_type != PATH_TYPE {
self.flush_cur_exp(FALSE_CODE);
} else {
if self.mem[self.cur_exp as usize].b0() != ENDPOINT {
self.flush_cur_exp(TRUE_CODE);
} else {
self.flush_cur_exp(FALSE_CODE);
}
}
self.cur_type = BOOLEAN_TYPE;
}
45 => { // make_pen_op
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
}
if self.cur_type == PATH_TYPE {
self.cur_type = FUTURE_PEN;
} else {
self.bad_unary(MAKE_PEN_OP);
}
}
44 => { // make_path_op
if self.cur_type == FUTURE_PEN {
self.materialize_pen();
}
if self.cur_type != PEN_TYPE {
self.bad_unary(MAKE_PATH_OP);
} else {
{ let t9 = self.make_path(self.cur_exp); self.flush_cur_exp(t9) };
self.cur_type = PATH_TYPE;
}
}
46 => { // total_weight_op
if self.cur_type != PICTURE_TYPE {
self.bad_unary(TOTAL_WEIGHT_OP);
} else {
{ let t10 = self.total_weight(self.cur_exp); self.flush_cur_exp(t10) };
}
}
43 => { // reverse
if self.cur_type == PATH_TYPE {
p = self.htap_ypoc(self.cur_exp);
if self.mem[p as usize].b1() == ENDPOINT {
p = self.mem[p as usize].rh();
}
self.toss_knot_list(self.cur_exp);
self.cur_exp = p;
} else {
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
} else {
self.bad_unary(REVERSE);
}
}
}
_ => {
}
}
if self.arith_error {
self.clear_arith();
}
}

pub fn bad_binary(&mut self, mut p: i32, mut c: i32) {
self.disp_err(p, 285);
self.disp_err(MEM_MIN, 838);
if c >= MIN_OF {
self.print_op(c);
}
self.print_known_or_unknown_type(self.mem[p as usize].b0(), p);
if c >= MIN_OF {
self.print(479);
} else {
self.print_op(c);
}
self.print_known_or_unknown_type(self.cur_type, self.cur_exp);
self.help_ptr = 3;
self.help_line[2] = 839;
self.help_line[1] = 848;
self.help_line[0] = 849;
self.put_get_error();
}

pub fn tarnished(&mut self, mut p: i32) -> i32 {
let mut result: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
q = self.mem[(p + 1) as usize].int();
r = q + self.big_node_size[(self.mem[p as usize].b0() - TRANSFORM_TYPE) as usize];
'exit_on1: {
loop {
r = r - 2;
if self.mem[r as usize].b0() == INDEPENDENT {
result = MEM_MIN + 1;
break 'exit_on1;
}
if r == q { break; } }
result = MEM_MIN;
}
result }

pub fn dep_finish(&mut self, mut v: i32, mut q: i32, mut t: i32) {
let mut p: i32 = Default::default();
let mut vv: i32 = Default::default();
if q == MEM_MIN {
p = self.cur_exp;
} else {
p = q;
}
self.mem[(p + 1) as usize].set_rh(v);
self.mem[p as usize].set_b0(t);
if self.mem[v as usize].lh() == MEM_MIN {
vv = self.mem[(v + 1) as usize].int();
if q == MEM_MIN {
self.flush_cur_exp(vv);
} else {
self.recycle_value(p);
self.mem[q as usize].set_b0(KNOWN);
let t4 = (q + 1) as usize;
self.mem[t4].set_int(vv);
}
} else {
if q == MEM_MIN {
self.cur_type = t;
}
}
if self.fix_needed {
self.fix_dependencies();
}
}

pub fn add_or_subtract(&mut self, mut p: i32, mut q: i32, mut c: i32) {
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
let mut r: i32 = Default::default();
let mut v: i32 = Default::default();
if q == MEM_MIN {
t = self.cur_type;
if t < DEPENDENT {
v = self.cur_exp;
} else {
v = self.mem[(self.cur_exp + 1) as usize].rh();
}
} else {
t = self.mem[q as usize].b0();
if t < DEPENDENT {
v = self.mem[(q + 1) as usize].int();
} else {
v = self.mem[(q + 1) as usize].rh();
}
}
'exit_on1: {
if t == KNOWN {
if c == MINUS {
v = -v;
}
if self.mem[p as usize].b0() == KNOWN {
v = self.slow_add(self.mem[(p + 1) as usize].int(), v);
if q == MEM_MIN {
self.cur_exp = v;
} else {
self.mem[(q + 1) as usize].set_int(v);
}
break 'exit_on1;
}
r = self.mem[(p + 1) as usize].rh();
while self.mem[r as usize].lh() != MEM_MIN {
r = self.mem[r as usize].rh();
}
let t3 = self.slow_add(self.mem[(r + 1) as usize].int(), v);
let t4 = (r + 1) as usize;
self.mem[t4].set_int(t3);
if q == MEM_MIN {
q = self.get_node(VALUE_NODE_SIZE);
self.cur_exp = q;
self.cur_type = self.mem[p as usize].b0();
self.mem[q as usize].set_b1(CAPSULE);
}
let t6 = (q + 1) as usize;
let t7 = self.mem[(p + 1) as usize].rh();
self.mem[t6].set_rh(t7);
let t8 = q as usize;
let t9 = self.mem[p as usize].b0();
self.mem[t8].set_b0(t9);
let t10 = (q + 1) as usize;
let t11 = self.mem[(p + 1) as usize].lh();
self.mem[t10].set_lh(t11);
let t12 = self.mem[(p + 1) as usize].lh() as usize;
self.mem[t12].set_rh(q);
self.mem[p as usize].set_b0(KNOWN);
} else {
if c == MINUS {
self.negate_dep_list(v);
}
if self.mem[p as usize].b0() == KNOWN {
while self.mem[v as usize].lh() != MEM_MIN {
v = self.mem[v as usize].rh();
}
let t14 = self.slow_add(self.mem[(p + 1) as usize].int(), self.mem[(v + 1) as usize].int());
let t15 = (v + 1) as usize;
self.mem[t15].set_int(t14);
} else {
s = self.mem[p as usize].b0();
r = self.mem[(p + 1) as usize].rh();
'done_on16: {
if t == DEPENDENT {
if s == DEPENDENT {
if (self.max_coef(r) + self.max_coef(v)) < 626349397 {
v = self.p_plus_q(v, r, DEPENDENT);
break 'done_on16;
}
}
t = PROTO_DEPENDENT;
v = self.p_over_v(v, 65536, DEPENDENT, PROTO_DEPENDENT);
}
if s == PROTO_DEPENDENT {
v = self.p_plus_q(v, r, PROTO_DEPENDENT);
} else {
v = self.p_plus_fq(v, 65536, r, PROTO_DEPENDENT, DEPENDENT);
}
}
if q != MEM_MIN {
self.dep_finish(v, q, t);
} else {
self.cur_type = t;
self.dep_finish(v, MEM_MIN, t);
}
}
}
}
}

pub fn dep_mult(&mut self, mut p: i32, mut v: i32, mut v_is_scaled: bool) {
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
'exit_on1: {
if p == MEM_MIN {
q = self.cur_exp;
} else {
if self.mem[p as usize].b0() != KNOWN {
q = p;
} else {
if v_is_scaled {
let t2 = self.take_scaled(self.mem[(p + 1) as usize].int(), v);
let t3 = (p + 1) as usize;
self.mem[t3].set_int(t2);
} else {
let t4 = self.take_fraction(self.mem[(p + 1) as usize].int(), v);
let t5 = (p + 1) as usize;
self.mem[t5].set_int(t4);
}
break 'exit_on1;
}
}
t = self.mem[q as usize].b0();
q = self.mem[(q + 1) as usize].rh();
s = t;
if t == DEPENDENT {
if v_is_scaled {
if { let t6 = self.max_coef(q); let t7 = v.abs(); let t8 = 626349397 - 1; let t9 = 65536; self.ab_vs_cd(t6, t7, t8, t9) } >= 0 {
t = PROTO_DEPENDENT;
}
}
}
q = self.p_times_v(q, v, s, t, v_is_scaled);
self.dep_finish(q, p, t);
}
}

pub fn hard_times(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut u: i32 = Default::default();
let mut v: i32 = Default::default();
if self.mem[p as usize].b0() == PAIR_TYPE {
q = self.stash_cur_exp();
self.unstash_cur_exp(p);
p = q;
}
r = self.mem[(self.cur_exp + 1) as usize].int();
u = self.mem[(r + 1) as usize].int();
v = self.mem[((r + 2) + 1) as usize].int();
let t1 = (r + 2) as usize;
let t2 = self.mem[p as usize].b0();
self.mem[t1].set_b0(t2);
{ let t3 = r + 2; let t4 = self.copy_dep_list(self.mem[(p + 1) as usize].rh()); self.new_dep(t3, t4) };
let t5 = r as usize;
let t6 = self.mem[p as usize].b0();
self.mem[t5].set_b0(t6);
let t7 = (r + 1) as usize;
let t8 = self.mem[(p + 1) as usize];
self.mem[t7] = t8;
let t9 = self.mem[(p + 1) as usize].lh() as usize;
self.mem[t9].set_rh(r);
self.free_node(p, VALUE_NODE_SIZE);
self.dep_mult(r, u, true);
self.dep_mult(r + 2, v, true);
}

pub fn dep_div(&mut self, mut p: i32, mut v: i32) {
let mut q: i32 = Default::default();
let mut s: i32 = Default::default();
let mut t: i32 = Default::default();
'exit_on1: {
if p == MEM_MIN {
q = self.cur_exp;
} else {
if self.mem[p as usize].b0() != KNOWN {
q = p;
} else {
let t2 = self.make_scaled(self.mem[(p + 1) as usize].int(), v);
let t3 = (p + 1) as usize;
self.mem[t3].set_int(t2);
break 'exit_on1;
}
}
t = self.mem[q as usize].b0();
q = self.mem[(q + 1) as usize].rh();
s = t;
if t == DEPENDENT {
if { let t4 = self.max_coef(q); let t5 = 65536; let t6 = 626349397 - 1; let t7 = v.abs(); self.ab_vs_cd(t4, t5, t6, t7) } >= 0 {
t = PROTO_DEPENDENT;
}
}
q = self.p_over_v(q, v, s, t);
self.dep_finish(q, p, t);
}
}

pub fn set_up_trans(&mut self, mut c: i32) {
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
if (c != TRANSFORMED_BY) || (self.cur_type != TRANSFORM_TYPE) {
p = self.stash_cur_exp();
self.cur_exp = self.id_transform();
self.cur_type = TRANSFORM_TYPE;
q = self.mem[(self.cur_exp + 1) as usize].int();
'done_on2: {
match c {
84 => { // rotated_by
if self.mem[p as usize].b0() == KNOWN {
self.n_sin_cos((self.mem[(p + 1) as usize].int() % 23592960) * 16);
let t3 = self.round_fraction(self.n_cos);
let t4 = ((q + 4) + 1) as usize;
self.mem[t4].set_int(t3);
let t5 = self.round_fraction(self.n_sin);
let t6 = ((q + 8) + 1) as usize;
self.mem[t6].set_int(t5);
let t7 = ((q + 6) + 1) as usize;
let t8 = -self.mem[((q + 8) + 1) as usize].int();
self.mem[t7].set_int(t8);
let t9 = ((q + 10) + 1) as usize;
let t10 = self.mem[((q + 4) + 1) as usize].int();
self.mem[t9].set_int(t10);
break 'done_on2;
}
}
85 => { // slanted_by
if self.mem[p as usize].b0() > PAIR_TYPE {
self.install(q + 6, p);
break 'done_on2;
}
}
86 => { // scaled_by
if self.mem[p as usize].b0() > PAIR_TYPE {
self.install(q + 4, p);
self.install(q + 10, p);
break 'done_on2;
}
}
87 => { // shifted_by
if self.mem[p as usize].b0() == PAIR_TYPE {
r = self.mem[(p + 1) as usize].int();
self.install(q, r);
self.install(q + 2, r + 2);
break 'done_on2;
}
}
89 => { // x_scaled
if self.mem[p as usize].b0() > PAIR_TYPE {
self.install(q + 4, p);
break 'done_on2;
}
}
90 => { // y_scaled
if self.mem[p as usize].b0() > PAIR_TYPE {
self.install(q + 10, p);
break 'done_on2;
}
}
91 => { // z_scaled
if self.mem[p as usize].b0() == PAIR_TYPE {
r = self.mem[(p + 1) as usize].int();
self.install(q + 4, r);
self.install(q + 10, r);
self.install(q + 8, r + 2);
if self.mem[(r + 2) as usize].b0() == KNOWN {
let t11 = ((r + 2) + 1) as usize;
let t12 = -self.mem[((r + 2) + 1) as usize].int();
self.mem[t11].set_int(t12);
} else {
self.negate_dep_list(self.mem[((r + 2) + 1) as usize].rh());
}
self.install(q + 6, r + 2);
break 'done_on2;
}
}
88 => { // transformed_by
}
_ => {
}
}
self.disp_err(p, 858);
self.help_ptr = 3;
self.help_line[2] = 859;
self.help_line[1] = 860;
self.help_line[0] = 538;
self.put_get_error();
}
self.recycle_value(p);
self.free_node(p, VALUE_NODE_SIZE);
}
q = self.mem[(self.cur_exp + 1) as usize].int();
r = q + TRANSFORM_NODE_SIZE;
'exit_on1: {
loop {
r = r - 2;
if self.mem[r as usize].b0() != KNOWN {
break 'exit_on1;
}
if r == q { break; } }
self.txx = self.mem[((q + 4) + 1) as usize].int();
self.txy = self.mem[((q + 6) + 1) as usize].int();
self.tyx = self.mem[((q + 8) + 1) as usize].int();
self.tyy = self.mem[((q + 10) + 1) as usize].int();
self.tx = self.mem[(q + 1) as usize].int();
self.ty = self.mem[((q + 2) + 1) as usize].int();
self.flush_cur_exp(0);
}
}

pub fn set_up_known_trans(&mut self, mut c: i32) {
self.set_up_trans(c);
if self.cur_type != KNOWN {
self.disp_err(MEM_MIN, 861);
self.help_ptr = 3;
self.help_line[2] = 862;
self.help_line[1] = 863;
self.help_line[0] = 538;
self.put_get_flush_error(0);
self.txx = 65536;
self.txy = 0;
self.tyx = 0;
self.tyy = 65536;
self.tx = 0;
self.ty = 0;
}
}

pub fn trans(&mut self, mut p: i32, mut q: i32) {
let mut v: i32 = Default::default();
v = (self.take_scaled(self.mem[p as usize].int(), self.txx) + self.take_scaled(self.mem[q as usize].int(), self.txy)) + self.tx;
let t1 = (self.take_scaled(self.mem[p as usize].int(), self.tyx) + self.take_scaled(self.mem[q as usize].int(), self.tyy)) + self.ty;
let t2 = q as usize;
self.mem[t2].set_int(t1);
self.mem[p as usize].set_int(v);
}

pub fn path_trans(&mut self, mut p: i32, mut c: i32) {
let mut q: i32 = Default::default();
self.set_up_known_trans(c);
self.unstash_cur_exp(p);
'exit_on1: {
if self.cur_type == PEN_TYPE {
if self.mem[(self.cur_exp + 9) as usize].int() == 0 {
if self.tx == 0 {
if self.ty == 0 {
break 'exit_on1;
}
}
}
{ let t2 = self.make_path(self.cur_exp); self.flush_cur_exp(t2) };
self.cur_type = FUTURE_PEN;
}
q = self.cur_exp;
loop {
if self.mem[q as usize].b0() != ENDPOINT {
self.trans(q + 3, q + 4);
}
self.trans(q + 1, q + 2);
if self.mem[q as usize].b1() != ENDPOINT {
self.trans(q + 5, q + 6);
}
q = self.mem[q as usize].rh();
if q == self.cur_exp { break; } }
}
}

pub fn edges_trans(&mut self, mut p: i32, mut c: i32) {
self.set_up_known_trans(c);
self.unstash_cur_exp(p);
self.cur_edges = self.cur_exp;
'exit_on1: {
if self.mem[self.cur_edges as usize].rh() == self.cur_edges {
break 'exit_on1;
}
if self.txx == 0 {
if self.tyy == 0 {
if (self.txy % 65536) == 0 {
if (self.tyx % 65536) == 0 {
self.xy_swap_edges();
self.txx = self.txy;
self.tyy = self.tyx;
self.txy = 0;
self.tyx = 0;
if self.mem[self.cur_edges as usize].rh() == self.cur_edges {
break 'exit_on1;
}
}
}
}
}
if self.txy == 0 {
if self.tyx == 0 {
if (self.txx % 65536) == 0 {
if (self.tyy % 65536) == 0 {
if (self.txx == 0) || (self.tyy == 0) {
self.toss_edges(self.cur_edges);
self.cur_exp = self.get_node(EDGE_HEADER_SIZE);
self.init_edges(self.cur_exp);
} else {
if self.txx < 0 {
self.x_reflect_edges();
self.txx = -self.txx;
}
if self.tyy < 0 {
self.y_reflect_edges();
self.tyy = -self.tyy;
}
if self.txx != 65536 {
self.x_scale_edges(self.txx / 65536);
}
if self.tyy != 65536 {
self.y_scale_edges(self.tyy / 65536);
}
self.tx = self.round_unscaled(self.tx);
self.ty = self.round_unscaled(self.ty);
if ((((((self.mem[(self.cur_edges + 2) as usize].lh() + self.tx) <= 0) || ((self.mem[(self.cur_edges + 2) as usize].rh() + self.tx) >= 8192)) || ((self.mem[(self.cur_edges + 1) as usize].lh() + self.ty) <= 0)) || ((self.mem[(self.cur_edges + 1) as usize].rh() + self.ty) >= 8191)) || (self.tx.abs() >= 4096)) || (self.ty.abs() >= 4096) {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(867);
self.help_ptr = 3;
self.help_line[2] = 868;
self.help_line[1] = 537;
self.help_line[0] = 538;
self.put_get_error();
} else {
if self.tx != 0 {
if !(((self.mem[(self.cur_edges + 3) as usize].lh() - self.tx) - 4096).abs() < 4096) {
self.fix_offset();
}
let t5 = (self.cur_edges + 2) as usize;
let t6 = self.mem[(self.cur_edges + 2) as usize].lh() + self.tx;
self.mem[t5].set_lh(t6);
let t7 = (self.cur_edges + 2) as usize;
let t8 = self.mem[(self.cur_edges + 2) as usize].rh() + self.tx;
self.mem[t7].set_rh(t8);
let t9 = (self.cur_edges + 3) as usize;
let t10 = self.mem[(self.cur_edges + 3) as usize].lh() - self.tx;
self.mem[t9].set_lh(t10);
let t11 = (self.cur_edges + 4) as usize;
self.mem[t11].set_int(0);
}
if self.ty != 0 {
let t12 = (self.cur_edges + 1) as usize;
let t13 = self.mem[(self.cur_edges + 1) as usize].lh() + self.ty;
self.mem[t12].set_lh(t13);
let t14 = (self.cur_edges + 1) as usize;
let t15 = self.mem[(self.cur_edges + 1) as usize].rh() + self.ty;
self.mem[t14].set_rh(t15);
let t16 = (self.cur_edges + 5) as usize;
let t17 = self.mem[(self.cur_edges + 5) as usize].lh() + self.ty;
self.mem[t16].set_lh(t17);
let t18 = (self.cur_edges + 4) as usize;
self.mem[t18].set_int(0);
}
}
}
break 'exit_on1;
}
}
}
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(864);
self.help_ptr = 3;
self.help_line[2] = 865;
self.help_line[1] = 866;
self.help_line[0] = 538;
self.put_get_error();
}
}

pub fn bilin1(&mut self, mut p: i32, mut t: i32, mut q: i32, mut u: i32, mut delta: i32) {
let mut r: i32 = Default::default();
if t != 65536 {
self.dep_mult(p, t, true);
}
if u != 0 {
if self.mem[q as usize].b0() == KNOWN {
delta = delta + self.take_scaled(self.mem[(q + 1) as usize].int(), u);
} else {
if self.mem[p as usize].b0() != PROTO_DEPENDENT {
if self.mem[p as usize].b0() == KNOWN {
{ let t1 = p; let t2 = self.const_dependency(self.mem[(p + 1) as usize].int()); self.new_dep(t1, t2) };
} else {
let t3 = self.p_times_v(self.mem[(p + 1) as usize].rh(), 65536, DEPENDENT, PROTO_DEPENDENT, true);
let t4 = (p + 1) as usize;
self.mem[t4].set_rh(t3);
}
self.mem[p as usize].set_b0(PROTO_DEPENDENT);
}
let t6 = self.p_plus_fq(self.mem[(p + 1) as usize].rh(), u, self.mem[(q + 1) as usize].rh(), PROTO_DEPENDENT, self.mem[q as usize].b0());
let t7 = (p + 1) as usize;
self.mem[t7].set_rh(t6);
}
}
if self.mem[p as usize].b0() == KNOWN {
let t8 = (p + 1) as usize;
let t9 = self.mem[(p + 1) as usize].int() + delta;
self.mem[t8].set_int(t9);
} else {
r = self.mem[(p + 1) as usize].rh();
while self.mem[r as usize].lh() != MEM_MIN {
r = self.mem[r as usize].rh();
}
delta = self.mem[(r + 1) as usize].int() + delta;
if r != self.mem[(p + 1) as usize].rh() {
let t10 = (r + 1) as usize;
self.mem[t10].set_int(delta);
} else {
self.recycle_value(p);
self.mem[p as usize].set_b0(KNOWN);
let t12 = (p + 1) as usize;
self.mem[t12].set_int(delta);
}
}
if self.fix_needed {
self.fix_dependencies();
}
}

pub fn add_mult_dep(&mut self, mut p: i32, mut v: i32, mut r: i32) {
if self.mem[r as usize].b0() == KNOWN {
let t1 = self.mem[(self.dep_final + 1) as usize].int() + self.take_scaled(self.mem[(r + 1) as usize].int(), v);
let t2 = (self.dep_final + 1) as usize;
self.mem[t2].set_int(t1);
} else {
let t3 = self.p_plus_fq(self.mem[(p + 1) as usize].rh(), v, self.mem[(r + 1) as usize].rh(), PROTO_DEPENDENT, self.mem[r as usize].b0());
let t4 = (p + 1) as usize;
self.mem[t4].set_rh(t3);
if self.fix_needed {
self.fix_dependencies();
}
}
}

pub fn bilin2(&mut self, mut p: i32, mut t: i32, mut v: i32, mut u: i32, mut q: i32) {
let mut vv: i32 = Default::default();
vv = self.mem[(p + 1) as usize].int();
self.mem[p as usize].set_b0(PROTO_DEPENDENT);
{ let t2 = p; let t3 = self.const_dependency(0); self.new_dep(t2, t3) };
if vv != 0 {
self.add_mult_dep(p, vv, t);
}
if v != 0 {
self.add_mult_dep(p, v, u);
}
if q != MEM_MIN {
self.add_mult_dep(p, 65536, q);
}
if self.mem[(p + 1) as usize].rh() == self.dep_final {
vv = self.mem[(self.dep_final + 1) as usize].int();
self.recycle_value(p);
self.mem[p as usize].set_b0(KNOWN);
let t5 = (p + 1) as usize;
self.mem[t5].set_int(vv);
}
}

pub fn bilin3(&mut self, mut p: i32, mut t: i32, mut v: i32, mut u: i32, mut delta: i32) {
if t != 65536 {
delta = delta + self.take_scaled(self.mem[(p + 1) as usize].int(), t);
} else {
delta = delta + self.mem[(p + 1) as usize].int();
}
if u != 0 {
let t1 = delta + self.take_scaled(v, u);
let t2 = (p + 1) as usize;
self.mem[t2].set_int(t1);
} else {
let t3 = (p + 1) as usize;
self.mem[t3].set_int(delta);
}
}

pub fn big_trans(&mut self, mut p: i32, mut c: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut s: i32 = Default::default();
s = self.big_node_size[(self.mem[p as usize].b0() - TRANSFORM_TYPE) as usize];
q = self.mem[(p + 1) as usize].int();
r = q + s;
'exit_on1: {
loop {
r = r - 2;
if self.mem[r as usize].b0() != KNOWN {
self.set_up_known_trans(c);
self.make_exp_copy(p);
r = self.mem[(self.cur_exp + 1) as usize].int();
if self.cur_type == TRANSFORM_TYPE {
self.bilin1(r + 10, self.tyy, q + 6, self.tyx, 0);
self.bilin1(r + 8, self.tyy, q + 4, self.tyx, 0);
self.bilin1(r + 6, self.txx, q + 10, self.txy, 0);
self.bilin1(r + 4, self.txx, q + 8, self.txy, 0);
}
self.bilin1(r + 2, self.tyy, q, self.tyx, self.ty);
self.bilin1(r, self.txx, q + 2, self.txy, self.tx);
break 'exit_on1;
}
if r == q { break; } }
self.set_up_trans(c);
if self.cur_type == KNOWN {
self.make_exp_copy(p);
r = self.mem[(self.cur_exp + 1) as usize].int();
if self.cur_type == TRANSFORM_TYPE {
self.bilin3(r + 10, self.tyy, self.mem[((q + 6) + 1) as usize].int(), self.tyx, 0);
self.bilin3(r + 8, self.tyy, self.mem[((q + 4) + 1) as usize].int(), self.tyx, 0);
self.bilin3(r + 6, self.txx, self.mem[((q + 10) + 1) as usize].int(), self.txy, 0);
self.bilin3(r + 4, self.txx, self.mem[((q + 8) + 1) as usize].int(), self.txy, 0);
}
self.bilin3(r + 2, self.tyy, self.mem[(q + 1) as usize].int(), self.tyx, self.ty);
self.bilin3(r, self.txx, self.mem[((q + 2) + 1) as usize].int(), self.txy, self.tx);
} else {
pp = self.stash_cur_exp();
qq = self.mem[(pp + 1) as usize].int();
self.make_exp_copy(p);
r = self.mem[(self.cur_exp + 1) as usize].int();
if self.cur_type == TRANSFORM_TYPE {
self.bilin2(r + 10, qq + 10, self.mem[((q + 6) + 1) as usize].int(), qq + 8, MEM_MIN);
self.bilin2(r + 8, qq + 10, self.mem[((q + 4) + 1) as usize].int(), qq + 8, MEM_MIN);
self.bilin2(r + 6, qq + 4, self.mem[((q + 10) + 1) as usize].int(), qq + 6, MEM_MIN);
self.bilin2(r + 4, qq + 4, self.mem[((q + 8) + 1) as usize].int(), qq + 6, MEM_MIN);
}
self.bilin2(r + 2, qq + 10, self.mem[(q + 1) as usize].int(), qq + 8, qq + 2);
self.bilin2(r, qq + 4, self.mem[((q + 2) + 1) as usize].int(), qq + 6, qq);
self.recycle_value(pp);
self.free_node(pp, VALUE_NODE_SIZE);
}
}
}

pub fn cat(&mut self, mut p: i32) {
let mut a: i32 = Default::default();
let mut b: i32 = Default::default();
let mut k: i32 = Default::default();
a = self.mem[(p + 1) as usize].int();
b = self.cur_exp;
if ((self.pool_ptr + (self.str_start[(a + 1) as usize] - self.str_start[a as usize])) + (self.str_start[(b + 1) as usize] - self.str_start[b as usize])) > self.max_pool_ptr {
if ((self.pool_ptr + (self.str_start[(a + 1) as usize] - self.str_start[a as usize])) + (self.str_start[(b + 1) as usize] - self.str_start[b as usize])) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = (self.pool_ptr + (self.str_start[(a + 1) as usize] - self.str_start[a as usize])) + (self.str_start[(b + 1) as usize] - self.str_start[b as usize]);
}
for t1 in self.str_start[a as usize]..=self.str_start[(a + 1) as usize] - 1 { k = t1;
let t2 = self.pool_ptr as usize;
let t3 = self.str_pool[k as usize];
self.str_pool[t2] = t3;
self.pool_ptr = self.pool_ptr + 1;
}
for t4 in self.str_start[b as usize]..=self.str_start[(b + 1) as usize] - 1 { k = t4;
let t5 = self.pool_ptr as usize;
let t6 = self.str_pool[k as usize];
self.str_pool[t5] = t6;
self.pool_ptr = self.pool_ptr + 1;
}
self.cur_exp = self.make_string();
if self.str_ref[b as usize] < MAX_STR_REF {
if self.str_ref[b as usize] > 1 {
let t7 = b as usize;
let t8 = self.str_ref[b as usize] - 1;
self.str_ref[t7] = t8;
} else {
self.flush_string(b);
}
}
}

pub fn chop_string(&mut self, mut p: i32) {
let mut a: i32 = Default::default();
let mut b: i32 = Default::default();
let mut l: i32 = Default::default();
let mut k: i32 = Default::default();
let mut s: i32 = Default::default();
let mut reversed: bool = Default::default();
a = self.round_unscaled(self.mem[(p + 1) as usize].int());
b = self.round_unscaled(self.mem[((p + 2) + 1) as usize].int());
if a <= b {
reversed = false;
} else {
reversed = true;
k = a;
a = b;
b = k;
}
s = self.cur_exp;
l = self.str_start[(s + 1) as usize] - self.str_start[s as usize];
if a < 0 {
a = 0;
if b < 0 {
b = 0;
}
}
if b > l {
b = l;
if a > l {
a = l;
}
}
if ((self.pool_ptr + b) - a) > self.max_pool_ptr {
if ((self.pool_ptr + b) - a) > POOL_SIZE {
self.overflow(257, POOL_SIZE - self.init_pool_ptr);
}
self.max_pool_ptr = (self.pool_ptr + b) - a;
}
if reversed {
for t1 in (self.str_start[s as usize] + a..=(self.str_start[s as usize] + b) - 1).rev() { k = t1;
let t2 = self.pool_ptr as usize;
let t3 = self.str_pool[k as usize];
self.str_pool[t2] = t3;
self.pool_ptr = self.pool_ptr + 1;
}
} else {
for t4 in self.str_start[s as usize] + a..=(self.str_start[s as usize] + b) - 1 { k = t4;
let t5 = self.pool_ptr as usize;
let t6 = self.str_pool[k as usize];
self.str_pool[t5] = t6;
self.pool_ptr = self.pool_ptr + 1;
}
}
self.cur_exp = self.make_string();
if self.str_ref[s as usize] < MAX_STR_REF {
if self.str_ref[s as usize] > 1 {
let t7 = s as usize;
let t8 = self.str_ref[s as usize] - 1;
self.str_ref[t7] = t8;
} else {
self.flush_string(s);
}
}
}

pub fn chop_path(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut qq: i32 = Default::default();
let mut rr: i32 = Default::default();
let mut ss: i32 = Default::default();
let mut a: i32 = Default::default();
let mut b: i32 = Default::default();
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
let mut reversed: bool = Default::default();
l = self.path_length();
a = self.mem[(p + 1) as usize].int();
b = self.mem[((p + 2) + 1) as usize].int();
if a <= b {
reversed = false;
} else {
reversed = true;
k = a;
a = b;
b = k;
}
if a < 0 {
if self.mem[self.cur_exp as usize].b0() == ENDPOINT {
a = 0;
if b < 0 {
b = 0;
}
} else {
loop {
a = a + l;
b = b + l;
if a >= 0 { break; } }
}
}
if b > l {
if self.mem[self.cur_exp as usize].b0() == ENDPOINT {
b = l;
if a > l {
a = l;
}
} else {
while a >= l {
a = a - l;
b = b - l;
}
}
}
q = self.cur_exp;
while a >= 65536 {
q = self.mem[q as usize].rh();
a = a - 65536;
b = b - 65536;
}
if b == a {
if a > 0 {
qq = self.mem[q as usize].rh();
self.split_cubic(q, a * 4096, self.mem[(qq + 1) as usize].int(), self.mem[(qq + 2) as usize].int());
q = self.mem[q as usize].rh();
}
pp = self.copy_knot(q);
qq = pp;
} else {
pp = self.copy_knot(q);
qq = pp;
loop {
q = self.mem[q as usize].rh();
rr = qq;
qq = self.copy_knot(q);
self.mem[rr as usize].set_rh(qq);
b = b - 65536;
if b <= 0 { break; } }
if a > 0 {
ss = pp;
pp = self.mem[pp as usize].rh();
self.split_cubic(ss, a * 4096, self.mem[(pp + 1) as usize].int(), self.mem[(pp + 2) as usize].int());
pp = self.mem[ss as usize].rh();
self.free_node(ss, KNOT_NODE_SIZE);
if rr == ss {
b = self.make_scaled(b, 65536 - a);
rr = pp;
}
}
if b < 0 {
self.split_cubic(rr, (b + 65536) * 4096, self.mem[(qq + 1) as usize].int(), self.mem[(qq + 2) as usize].int());
self.free_node(qq, KNOT_NODE_SIZE);
qq = self.mem[rr as usize].rh();
}
}
self.mem[pp as usize].set_b0(ENDPOINT);
self.mem[qq as usize].set_b1(ENDPOINT);
self.mem[qq as usize].set_rh(pp);
self.toss_knot_list(self.cur_exp);
if reversed {
self.cur_exp = { let t5 = self.htap_ypoc(pp) as usize; self.mem[t5] }.rh();
self.toss_knot_list(pp);
} else {
self.cur_exp = pp;
}
}

pub fn pair_value(&mut self, mut x: i32, mut y: i32) {
let mut p: i32 = Default::default();
p = self.get_node(VALUE_NODE_SIZE);
self.flush_cur_exp(p);
self.cur_type = PAIR_TYPE;
self.mem[p as usize].set_b0(PAIR_TYPE);
self.mem[p as usize].set_b1(CAPSULE);
self.init_big_node(p);
p = self.mem[(p + 1) as usize].int();
self.mem[p as usize].set_b0(KNOWN);
self.mem[(p + 1) as usize].set_int(x);
self.mem[(p + 2) as usize].set_b0(KNOWN);
self.mem[((p + 2) + 1) as usize].set_int(y);
}

pub fn set_up_offset(&mut self, mut p: i32) {
self.find_offset(self.mem[(p + 1) as usize].int(), self.mem[((p + 2) + 1) as usize].int(), self.cur_exp);
self.pair_value(self.cur_x, self.cur_y);
}

pub fn set_up_direction_time(&mut self, mut p: i32) {
{ let t1 = self.find_direction_time(self.mem[(p + 1) as usize].int(), self.mem[((p + 2) + 1) as usize].int(), self.cur_exp); self.flush_cur_exp(t1) };
}

pub fn find_point(&mut self, mut v: i32, mut c: i32) {
let mut p: i32 = Default::default();
let mut n: i32 = Default::default();
let mut q: i32 = Default::default();
p = self.cur_exp;
if self.mem[p as usize].b0() == ENDPOINT {
n = -65536;
} else {
n = 0;
}
loop {
p = self.mem[p as usize].rh();
n = n + 65536;
if p == self.cur_exp { break; } }
if n == 0 {
v = 0;
} else {
if v < 0 {
if self.mem[p as usize].b0() == ENDPOINT {
v = 0;
} else {
v = (n - 1) - (((-v) - 1) % n);
}
} else {
if v > n {
if self.mem[p as usize].b0() == ENDPOINT {
v = n;
} else {
v = v % n;
}
}
}
}
p = self.cur_exp;
while v >= 65536 {
p = self.mem[p as usize].rh();
v = v - 65536;
}
if v != 0 {
q = self.mem[p as usize].rh();
self.split_cubic(p, v * 4096, self.mem[(q + 1) as usize].int(), self.mem[(q + 2) as usize].int());
p = self.mem[p as usize].rh();
}
match c {
97 => { // point_of
self.pair_value(self.mem[(p + 1) as usize].int(), self.mem[(p + 2) as usize].int());
}
98 => { // precontrol_of
if self.mem[p as usize].b0() == ENDPOINT {
self.pair_value(self.mem[(p + 1) as usize].int(), self.mem[(p + 2) as usize].int());
} else {
self.pair_value(self.mem[(p + 3) as usize].int(), self.mem[(p + 4) as usize].int());
}
}
99 => { // postcontrol_of
if self.mem[p as usize].b1() == ENDPOINT {
self.pair_value(self.mem[(p + 1) as usize].int(), self.mem[(p + 2) as usize].int());
} else {
self.pair_value(self.mem[(p + 5) as usize].int(), self.mem[(p + 6) as usize].int());
}
}
_ => {
}
}
}

pub fn do_binary(&mut self, mut p: i32, mut c: i32) {
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut rr: i32 = Default::default();
let mut old_p: i32 = Default::default();
let mut old_exp: i32 = Default::default();
let mut v: i32 = Default::default();
if self.arith_error {
self.clear_arith();
}
if self.internal[(TRACING_COMMANDS - 1) as usize] > 131072 {
self.begin_diagnostic();
self.print_nl(850);
self.print_exp(p, 0);
self.print_char(41);
self.print_op(c);
self.print_char(40);
self.print_exp(MEM_MIN, 0);
self.print(842);
self.end_diagnostic(false);
}
match self.mem[p as usize].b0() {
13 | 14 => { // transform_type, pair_type
old_p = self.tarnished(p);
}
19 => { // independent
old_p = MEM_MIN + 1;
}
_ => {
old_p = MEM_MIN;
}
}
if old_p != MEM_MIN {
q = self.stash_cur_exp();
old_p = p;
self.make_exp_copy(old_p);
p = self.stash_cur_exp();
self.unstash_cur_exp(q);
}
match self.cur_type {
13 | 14 => { // transform_type, pair_type
old_exp = self.tarnished(self.cur_exp);
}
19 => { // independent
old_exp = MEM_MIN + 1;
}
_ => {
old_exp = MEM_MIN;
}
}
if old_exp != MEM_MIN {
old_exp = self.cur_exp;
self.make_exp_copy(old_exp);
}
'exit_on1: {
match c {
69 | 70 => { // plus, minus
if (self.cur_type < PAIR_TYPE) || (self.mem[p as usize].b0() < PAIR_TYPE) {
if (self.cur_type == PICTURE_TYPE) && (self.mem[p as usize].b0() == PICTURE_TYPE) {
if c == MINUS {
self.negate_edges(self.cur_exp);
}
self.cur_edges = self.cur_exp;
self.merge_edges(self.mem[(p + 1) as usize].int());
} else {
self.bad_binary(p, c);
}
} else {
if self.cur_type == PAIR_TYPE {
if self.mem[p as usize].b0() != PAIR_TYPE {
self.bad_binary(p, c);
} else {
q = self.mem[(p + 1) as usize].int();
r = self.mem[(self.cur_exp + 1) as usize].int();
self.add_or_subtract(q, r, c);
self.add_or_subtract(q + 2, r + 2, c);
}
} else {
if self.mem[p as usize].b0() == PAIR_TYPE {
self.bad_binary(p, c);
} else {
self.add_or_subtract(p, MEM_MIN, c);
}
}
}
}
77 | 78 | 79 | 80 | 81 | 82 => { // less_than, less_or_equal, greater_than, greater_or_equal, equal_to, unequal_to
'done_on2: {
if (self.cur_type > PAIR_TYPE) && (self.mem[p as usize].b0() > PAIR_TYPE) {
self.add_or_subtract(p, MEM_MIN, MINUS);
} else {
if self.cur_type != self.mem[p as usize].b0() {
self.bad_binary(p, c);
break 'done_on2;
} else {
if self.cur_type == STRING_TYPE {
{ let t3 = self.str_vs_str(self.mem[(p + 1) as usize].int(), self.cur_exp); self.flush_cur_exp(t3) };
} else {
if (self.cur_type == UNKNOWN_STRING) || (self.cur_type == UNKNOWN_BOOLEAN) {
q = self.mem[(self.cur_exp + 1) as usize].int();
while (q != self.cur_exp) && (q != p) {
q = self.mem[(q + 1) as usize].int();
}
if q == p {
self.flush_cur_exp(0);
}
} else {
if (self.cur_type == PAIR_TYPE) || (self.cur_type == TRANSFORM_TYPE) {
q = self.mem[(p + 1) as usize].int();
r = self.mem[(self.cur_exp + 1) as usize].int();
rr = (r + self.big_node_size[(self.cur_type - TRANSFORM_TYPE) as usize]) - 2;
'done1_on4: {
loop {
self.add_or_subtract(q, r, MINUS);
if self.mem[r as usize].b0() != KNOWN {
break 'done1_on4;
}
if self.mem[(r + 1) as usize].int() != 0 {
break 'done1_on4;
}
if r == rr {
break 'done1_on4;
}
q = q + 2;
r = r + 2;
}
}
self.take_part(X_PART + ((r - self.mem[(self.cur_exp + 1) as usize].int()) / 2));
} else {
if self.cur_type == BOOLEAN_TYPE {
self.flush_cur_exp(self.cur_exp - self.mem[(p + 1) as usize].int());
} else {
self.bad_binary(p, c);
break 'done_on2;
}
}
}
}
}
}
if self.cur_type != KNOWN {
if self.cur_type < KNOWN {
self.disp_err(p, 285);
self.help_ptr = 1;
self.help_line[0] = 851;
} else {
self.help_ptr = 2;
self.help_line[1] = 852;
self.help_line[0] = 853;
}
self.disp_err(MEM_MIN, 854);
self.put_get_flush_error(FALSE_CODE);
} else {
match c {
77 => { // less_than
if self.cur_exp < 0 {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
}
78 => { // less_or_equal
if self.cur_exp <= 0 {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
}
79 => { // greater_than
if self.cur_exp > 0 {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
}
80 => { // greater_or_equal
if self.cur_exp >= 0 {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
}
81 => { // equal_to
if self.cur_exp == 0 {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
}
82 => { // unequal_to
if self.cur_exp != 0 {
self.cur_exp = TRUE_CODE;
} else {
self.cur_exp = FALSE_CODE;
}
}
_ => {
}
}
}
self.cur_type = BOOLEAN_TYPE;
}
}
76 | 75 => { // and_op, or_op
if (self.mem[p as usize].b0() != BOOLEAN_TYPE) || (self.cur_type != BOOLEAN_TYPE) {
self.bad_binary(p, c);
} else {
if self.mem[(p + 1) as usize].int() == ((c + FALSE_CODE) - AND_OP) {
self.cur_exp = self.mem[(p + 1) as usize].int();
}
}
}
71 => { // times
if (self.cur_type < PAIR_TYPE) || (self.mem[p as usize].b0() < PAIR_TYPE) {
self.bad_binary(p, TIMES);
} else {
if (self.cur_type == KNOWN) || (self.mem[p as usize].b0() == KNOWN) {
if self.mem[p as usize].b0() == KNOWN {
v = self.mem[(p + 1) as usize].int();
self.free_node(p, VALUE_NODE_SIZE);
} else {
v = self.cur_exp;
self.unstash_cur_exp(p);
}
if self.cur_type == KNOWN {
self.cur_exp = self.take_scaled(self.cur_exp, v);
} else {
if self.cur_type == PAIR_TYPE {
p = self.mem[(self.cur_exp + 1) as usize].int();
self.dep_mult(p, v, true);
self.dep_mult(p + 2, v, true);
} else {
self.dep_mult(MEM_MIN, v, true);
}
}
break 'exit_on1;
} else {
if (self.nice_pair(p, self.mem[p as usize].b0()) && (self.cur_type > PAIR_TYPE)) || (self.nice_pair(self.cur_exp, self.cur_type) && (self.mem[p as usize].b0() > PAIR_TYPE)) {
self.hard_times(p);
break 'exit_on1;
} else {
self.bad_binary(p, TIMES);
}
}
}
}
72 => { // over
if (self.cur_type != KNOWN) || (self.mem[p as usize].b0() < PAIR_TYPE) {
self.bad_binary(p, OVER);
} else {
v = self.cur_exp;
self.unstash_cur_exp(p);
if v == 0 {
self.disp_err(MEM_MIN, 784);
self.help_ptr = 2;
self.help_line[1] = 856;
self.help_line[0] = 857;
self.put_get_error();
} else {
if self.cur_type == KNOWN {
self.cur_exp = self.make_scaled(self.cur_exp, v);
} else {
if self.cur_type == PAIR_TYPE {
p = self.mem[(self.cur_exp + 1) as usize].int();
self.dep_div(p, v);
self.dep_div(p + 2, v);
} else {
self.dep_div(MEM_MIN, v);
}
}
}
break 'exit_on1;
}
}
73 | 74 => { // pythag_add, pythag_sub
if (self.cur_type == KNOWN) && (self.mem[p as usize].b0() == KNOWN) {
if c == PYTHAG_ADD {
self.cur_exp = self.pyth_add(self.mem[(p + 1) as usize].int(), self.cur_exp);
} else {
self.cur_exp = self.pyth_sub(self.mem[(p + 1) as usize].int(), self.cur_exp);
}
} else {
self.bad_binary(p, c);
}
}
84 | 85 | 86 | 87 | 88 | 89 | 90 | 91 => { // rotated_by, slanted_by, scaled_by, shifted_by, transformed_by, x_scaled, y_scaled, z_scaled
if ((self.mem[p as usize].b0() == PATH_TYPE) || (self.mem[p as usize].b0() == FUTURE_PEN)) || (self.mem[p as usize].b0() == PEN_TYPE) {
self.path_trans(p, c);
break 'exit_on1;
} else {
if (self.mem[p as usize].b0() == PAIR_TYPE) || (self.mem[p as usize].b0() == TRANSFORM_TYPE) {
self.big_trans(p, c);
} else {
if self.mem[p as usize].b0() == PICTURE_TYPE {
self.edges_trans(p, c);
break 'exit_on1;
} else {
self.bad_binary(p, c);
}
}
}
}
83 => { // concatenate
if (self.cur_type == STRING_TYPE) && (self.mem[p as usize].b0() == STRING_TYPE) {
self.cat(p);
} else {
self.bad_binary(p, CONCATENATE);
}
}
94 => { // substring_of
if self.nice_pair(p, self.mem[p as usize].b0()) && (self.cur_type == STRING_TYPE) {
self.chop_string(self.mem[(p + 1) as usize].int());
} else {
self.bad_binary(p, SUBSTRING_OF);
}
}
95 => { // subpath_of
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
}
if self.nice_pair(p, self.mem[p as usize].b0()) && (self.cur_type == PATH_TYPE) {
self.chop_path(self.mem[(p + 1) as usize].int());
} else {
self.bad_binary(p, SUBPATH_OF);
}
}
97 | 98 | 99 => { // point_of, precontrol_of, postcontrol_of
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
}
if (self.cur_type == PATH_TYPE) && (self.mem[p as usize].b0() == KNOWN) {
self.find_point(self.mem[(p + 1) as usize].int(), c);
} else {
self.bad_binary(p, c);
}
}
100 => { // pen_offset_of
if self.cur_type == FUTURE_PEN {
self.materialize_pen();
}
if (self.cur_type == PEN_TYPE) && self.nice_pair(p, self.mem[p as usize].b0()) {
self.set_up_offset(self.mem[(p + 1) as usize].int());
} else {
self.bad_binary(p, PEN_OFFSET_OF);
}
}
96 => { // direction_time_of
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
}
if (self.cur_type == PATH_TYPE) && self.nice_pair(p, self.mem[p as usize].b0()) {
self.set_up_direction_time(self.mem[(p + 1) as usize].int());
} else {
self.bad_binary(p, DIRECTION_TIME_OF);
}
}
92 => { // intersect
if self.mem[p as usize].b0() == PAIR_TYPE {
q = self.stash_cur_exp();
self.unstash_cur_exp(p);
self.pair_to_path();
p = self.stash_cur_exp();
self.unstash_cur_exp(q);
}
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
}
if (self.cur_type == PATH_TYPE) && (self.mem[p as usize].b0() == PATH_TYPE) {
self.path_intersection(self.mem[(p + 1) as usize].int(), self.cur_exp);
self.pair_value(self.cur_t, self.cur_tt);
} else {
self.bad_binary(p, INTERSECT);
}
}
_ => {
}
}
self.recycle_value(p);
self.free_node(p, VALUE_NODE_SIZE);
}
if self.arith_error {
self.clear_arith();
}
if old_p != MEM_MIN {
self.recycle_value(old_p);
self.free_node(old_p, VALUE_NODE_SIZE);
}
if old_exp != MEM_MIN {
self.recycle_value(old_exp);
self.free_node(old_exp, VALUE_NODE_SIZE);
}
}

pub fn frac_mult(&mut self, mut n: i32, mut d: i32) {
let mut p: i32 = Default::default();
let mut old_exp: i32 = Default::default();
let mut v: i32 = Default::default();
if self.internal[(TRACING_COMMANDS - 1) as usize] > 131072 {
self.begin_diagnostic();
self.print_nl(850);
self.print_scaled(n);
self.print_char(47);
self.print_scaled(d);
self.print(855);
self.print_exp(MEM_MIN, 0);
self.print(842);
self.end_diagnostic(false);
}
match self.cur_type {
13 | 14 => { // transform_type, pair_type
old_exp = self.tarnished(self.cur_exp);
}
19 => { // independent
old_exp = MEM_MIN + 1;
}
_ => {
old_exp = MEM_MIN;
}
}
if old_exp != MEM_MIN {
old_exp = self.cur_exp;
self.make_exp_copy(old_exp);
}
v = self.make_fraction(n, d);
if self.cur_type == KNOWN {
self.cur_exp = self.take_fraction(self.cur_exp, v);
} else {
if self.cur_type == PAIR_TYPE {
p = self.mem[(self.cur_exp + 1) as usize].int();
self.dep_mult(p, v, false);
self.dep_mult(p + 2, v, false);
} else {
self.dep_mult(MEM_MIN, v, false);
}
}
if old_exp != MEM_MIN {
self.recycle_value(old_exp);
self.free_node(old_exp, VALUE_NODE_SIZE);
}
}

pub fn gf_swap(&mut self) {
if self.gf_limit == GF_BUF_SIZE {
self.write_gf(0, self.half_buf - 1);
self.gf_limit = self.half_buf;
self.gf_offset = self.gf_offset + GF_BUF_SIZE;
self.gf_ptr = 0;
} else {
self.write_gf(self.half_buf, GF_BUF_SIZE - 1);
self.gf_limit = GF_BUF_SIZE;
}
}

pub fn gf_four(&mut self, mut x: i32) {
if x >= 0 {
let t1 = self.gf_ptr as usize;
let t2 = (x / 16777216) as u8;
self.gf_buf[t1] = t2;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
x = x + 1073741824;
x = x + 1073741824;
let t3 = self.gf_ptr as usize;
let t4 = ((x / 16777216) + 128) as u8;
self.gf_buf[t3] = t4;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}
x = x % 16777216;
let t5 = self.gf_ptr as usize;
let t6 = (x / 65536) as u8;
self.gf_buf[t5] = t6;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
x = x % 65536;
let t7 = self.gf_ptr as usize;
let t8 = (x / 256) as u8;
self.gf_buf[t7] = t8;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t9 = self.gf_ptr as usize;
let t10 = (x % 256) as u8;
self.gf_buf[t9] = t10;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}

pub fn gf_two(&mut self, mut x: i32) {
let t1 = self.gf_ptr as usize;
let t2 = (x / 256) as u8;
self.gf_buf[t1] = t2;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t3 = self.gf_ptr as usize;
let t4 = (x % 256) as u8;
self.gf_buf[t3] = t4;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}

pub fn gf_three(&mut self, mut x: i32) {
let t1 = self.gf_ptr as usize;
let t2 = (x / 65536) as u8;
self.gf_buf[t1] = t2;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t3 = self.gf_ptr as usize;
let t4 = ((x % 65536) / 256) as u8;
self.gf_buf[t3] = t4;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t5 = self.gf_ptr as usize;
let t6 = (x % 256) as u8;
self.gf_buf[t5] = t6;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}

pub fn gf_paint(&mut self, mut d: i32) {
if d < 64 {
let t1 = self.gf_ptr as usize;
let t2 = (PAINT_0 + d) as u8;
self.gf_buf[t1] = t2;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
if d < 256 {
let t3 = self.gf_ptr as usize;
let t4 = (PAINT1) as u8;
self.gf_buf[t3] = t4;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t5 = self.gf_ptr as usize;
let t6 = (d) as u8;
self.gf_buf[t5] = t6;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
let t7 = self.gf_ptr as usize;
let t8 = (PAINT1 + 1) as u8;
self.gf_buf[t7] = t8;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_two(d);
}
}
}

pub fn gf_string(&mut self, mut s: i32, mut t: i32) {
let mut k: i32 = Default::default();
let mut l: i32 = Default::default();
if s != 0 {
l = self.str_start[(s + 1) as usize] - self.str_start[s as usize];
if t != 0 {
l = l + (self.str_start[(t + 1) as usize] - self.str_start[t as usize]);
}
if l <= 255 {
let t1 = self.gf_ptr as usize;
let t2 = (XXX1) as u8;
self.gf_buf[t1] = t2;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t3 = self.gf_ptr as usize;
let t4 = (l) as u8;
self.gf_buf[t3] = t4;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
let t5 = self.gf_ptr as usize;
let t6 = (XXX3) as u8;
self.gf_buf[t5] = t6;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_three(l);
}
for t7 in self.str_start[s as usize]..=self.str_start[(s + 1) as usize] - 1 { k = t7;
let t8 = self.gf_ptr as usize;
let t9 = self.str_pool[k as usize];
self.gf_buf[t8] = t9;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}
}
if t != 0 {
for t10 in self.str_start[t as usize]..=self.str_start[(t + 1) as usize] - 1 { k = t10;
let t11 = self.gf_ptr as usize;
let t12 = self.str_pool[k as usize];
self.gf_buf[t11] = t12;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
}
}
}

pub fn gf_boc(&mut self, mut min_m: i32, mut max_m: i32, mut min_n: i32, mut max_n: i32) {
if min_m < self.gf_min_m {
self.gf_min_m = min_m;
}
if max_n > self.gf_max_n {
self.gf_max_n = max_n;
}
'exit_on1: {
if self.boc_p == (-1) {
if self.boc_c >= 0 {
if self.boc_c < 256 {
if (max_m - min_m) >= 0 {
if (max_m - min_m) < 256 {
if max_m >= 0 {
if max_m < 256 {
if (max_n - min_n) >= 0 {
if (max_n - min_n) < 256 {
if max_n >= 0 {
if max_n < 256 {
let t2 = self.gf_ptr as usize;
let t3 = (BOC1) as u8;
self.gf_buf[t2] = t3;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t4 = self.gf_ptr as usize;
let t5 = (self.boc_c) as u8;
self.gf_buf[t4] = t5;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t6 = self.gf_ptr as usize;
let t7 = (max_m - min_m) as u8;
self.gf_buf[t6] = t7;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t8 = self.gf_ptr as usize;
let t9 = (max_m) as u8;
self.gf_buf[t8] = t9;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t10 = self.gf_ptr as usize;
let t11 = (max_n - min_n) as u8;
self.gf_buf[t10] = t11;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t12 = self.gf_ptr as usize;
let t13 = (max_n) as u8;
self.gf_buf[t12] = t13;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
break 'exit_on1;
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
}
let t14 = self.gf_ptr as usize;
let t15 = (BOC) as u8;
self.gf_buf[t14] = t15;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(self.boc_c);
self.gf_four(self.boc_p);
self.gf_four(min_m);
self.gf_four(max_m);
self.gf_four(min_n);
self.gf_four(max_n);
}
}

pub fn init_gf(&mut self) {
let mut k: i32 = Default::default();
let mut t: i32 = Default::default();
self.gf_min_m = 4096;
self.gf_max_m = -4096;
self.gf_min_n = 4096;
self.gf_max_n = -4096;
for t1 in 0..=255 { k = t1;
self.char_ptr[k as usize] = -1;
}
if self.internal[(HPPP - 1) as usize] <= 0 {
self.gf_ext = 1054;
} else {
self.old_setting = self.selector;
self.selector = NEW_STRING;
self.print_char(46);
{ let t3 = self.make_scaled(self.internal[(HPPP - 1) as usize], 59429463); self.print_int(t3) };
self.print(1055);
self.gf_ext = self.make_string();
self.selector = self.old_setting;
}
if self.job_name == 0 {
self.open_log_file();
}
self.pack_job_name(self.gf_ext);
while !self.b_open_out(Stream::GfFile) {
self.prompt_file_name(756, self.gf_ext);
}
self.output_file_name = self.b_make_name_string(Stream::GfFile);
let t4 = self.gf_ptr as usize;
let t5 = (PRE) as u8;
self.gf_buf[t4] = t5;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t6 = self.gf_ptr as usize;
let t7 = (GF_ID_BYTE) as u8;
self.gf_buf[t6] = t7;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.old_setting = self.selector;
self.selector = NEW_STRING;
self.print(1053);
{ let t8 = self.round_unscaled(self.internal[(YEAR - 1) as usize]); self.print_int(t8) };
self.print_char(46);
{ let t9 = self.round_unscaled(self.internal[(MONTH - 1) as usize]); self.print_dd(t9) };
self.print_char(46);
{ let t10 = self.round_unscaled(self.internal[(DAY - 1) as usize]); self.print_dd(t10) };
self.print_char(58);
t = self.round_unscaled(self.internal[(TIME - 1) as usize]);
self.print_dd(t / 60);
self.print_dd(t % 60);
self.selector = self.old_setting;
let t11 = self.gf_ptr as usize;
let t12 = (self.pool_ptr - self.str_start[self.str_ptr as usize]) as u8;
self.gf_buf[t11] = t12;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
{ let t13 = 0; let t14 = self.make_string(); self.gf_string(t13, t14) };
self.str_ptr = self.str_ptr - 1;
self.pool_ptr = self.str_start[self.str_ptr as usize];
self.gf_prev_ptr = self.gf_offset + self.gf_ptr;
}

pub fn ship_out(&mut self, mut c: i32) {
let mut f: i32 = Default::default();
let mut prev_m: i32 = Default::default();
let mut m: i32 = Default::default();
let mut mm: i32 = Default::default();
let mut prev_n: i32 = Default::default();
let mut n: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut prev_w: i32 = Default::default();
let mut w: i32 = Default::default();
let mut ww: i32 = Default::default();
let mut d: i32 = Default::default();
let mut delta: i32 = Default::default();
let mut cur_min_m: i32 = Default::default();
let mut x_off: i32 = Default::default();
let mut y_off: i32 = Default::default();
if self.output_file_name == 0 {
self.init_gf();
}
f = self.round_unscaled(self.internal[(CHAR_EXT - 1) as usize]);
x_off = self.round_unscaled(self.internal[(X_OFFSET - 1) as usize]);
y_off = self.round_unscaled(self.internal[(Y_OFFSET - 1) as usize]);
if self.term_offset > (MAX_PRINT_LINE - 9) {
self.print_ln();
} else {
if (self.term_offset > 0) || (self.file_offset > 0) {
self.print_char(32);
}
}
self.print_char(91);
self.print_int(c);
if f != 0 {
self.print_char(46);
self.print_int(f);
}
self.flush_terminal();
self.boc_c = (256 * f) + c;
self.boc_p = self.char_ptr[c as usize];
let t1 = c as usize;
let t2 = self.gf_prev_ptr;
self.char_ptr[t1] = t2;
if self.internal[(PROOFING - 1) as usize] > 0 {
if x_off != 0 {
self.gf_string(438, 0);
let t3 = self.gf_ptr as usize;
let t4 = (YYY) as u8;
self.gf_buf[t3] = t4;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(x_off * 65536);
}
if y_off != 0 {
self.gf_string(439, 0);
let t5 = self.gf_ptr as usize;
let t6 = (YYY) as u8;
self.gf_buf[t5] = t6;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(y_off * 65536);
}
}
prev_n = 4096;
p = self.mem[self.cur_edges as usize].lh();
n = self.mem[(self.cur_edges + 1) as usize].rh() - ZERO_FIELD;
while p != self.cur_edges {
if self.mem[(p + 1) as usize].lh() > (MEM_MIN + 1) {
self.sort_edges(p);
}
q = self.mem[(p + 1) as usize].rh();
w = 0;
prev_m = -268435456;
ww = 0;
prev_w = 0;
m = prev_m;
loop {
if q == 3000000 {
mm = 268435456;
} else {
d = self.mem[q as usize].lh() - 0;
mm = d / 8;
ww = (ww + (d % 8)) - ZERO_W;
}
if mm != m {
if prev_w <= 0 {
if w > 0 {
if prev_m == (-268435456) {
'done_on7: {
if prev_n == 4096 {
self.gf_boc((self.mem[(self.cur_edges + 2) as usize].lh() + x_off) - ZERO_FIELD, (self.mem[(self.cur_edges + 2) as usize].rh() + x_off) - ZERO_FIELD, (self.mem[(self.cur_edges + 1) as usize].lh() + y_off) - ZERO_FIELD, n + y_off);
cur_min_m = (self.mem[(self.cur_edges + 2) as usize].lh() - ZERO_FIELD) + self.mem[(self.cur_edges + 3) as usize].lh();
} else {
if prev_n > (n + 1) {
delta = (prev_n - n) - 1;
if delta < 256 {
let t8 = self.gf_ptr as usize;
let t9 = (SKIP1) as u8;
self.gf_buf[t8] = t9;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
let t10 = self.gf_ptr as usize;
let t11 = (delta) as u8;
self.gf_buf[t10] = t11;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
let t12 = self.gf_ptr as usize;
let t13 = (SKIP1 + 1) as u8;
self.gf_buf[t12] = t13;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_two(delta);
}
} else {
delta = m - cur_min_m;
if delta > MAX_NEW_ROW {
let t14 = self.gf_ptr as usize;
let t15 = (SKIP0) as u8;
self.gf_buf[t14] = t15;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
} else {
let t16 = self.gf_ptr as usize;
let t17 = (NEW_ROW_0 + delta) as u8;
self.gf_buf[t16] = t17;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
break 'done_on7;
}
}
}
self.gf_paint(m - cur_min_m);
}
prev_n = n;
} else {
self.gf_paint(m - prev_m);
}
prev_m = m;
prev_w = w;
}
} else {
if w <= 0 {
self.gf_paint(m - prev_m);
prev_m = m;
prev_w = w;
}
}
m = mm;
}
w = ww;
q = self.mem[q as usize].rh();
if mm == 268435456 { break; } }
if w != 0 {
self.print_nl(1057);
}
if ((prev_m - self.mem[(self.cur_edges + 3) as usize].lh()) + x_off) > self.gf_max_m {
self.gf_max_m = (prev_m - self.mem[(self.cur_edges + 3) as usize].lh()) + x_off;
}
p = self.mem[p as usize].lh();
n = n - 1;
}
if prev_n == 4096 {
self.gf_boc(0, 0, 0, 0);
if self.gf_max_m < 0 {
self.gf_max_m = 0;
}
if self.gf_min_n > 0 {
self.gf_min_n = 0;
}
} else {
if (prev_n + y_off) < self.gf_min_n {
self.gf_min_n = prev_n + y_off;
}
}
let t18 = self.gf_ptr as usize;
let t19 = (EOC) as u8;
self.gf_buf[t18] = t19;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_prev_ptr = self.gf_offset + self.gf_ptr;
self.total_chars = self.total_chars + 1;
self.print_char(93);
self.flush_terminal();
if self.internal[(TRACING_OUTPUT - 1) as usize] > 0 {
self.print_edges(1056, true, x_off, y_off);
}
}

pub fn try_eq(&mut self, mut l: i32, mut r: i32) {
let mut p: i32 = Default::default();
let mut t: i32 = Default::default();
let mut q: i32 = Default::default();
let mut pp: i32 = Default::default();
let mut tt: i32 = Default::default();
let mut copied: bool = Default::default();
t = self.mem[l as usize].b0();
if t == KNOWN {
t = DEPENDENT;
p = self.const_dependency(-self.mem[(l + 1) as usize].int());
q = p;
} else {
if t == INDEPENDENT {
t = DEPENDENT;
p = self.single_dependency(l);
let t2 = (p + 1) as usize;
let t3 = -self.mem[(p + 1) as usize].int();
self.mem[t2].set_int(t3);
q = self.dep_final;
} else {
p = self.mem[(l + 1) as usize].rh();
q = p;
'done_on4: {
loop {
let t5 = (q + 1) as usize;
let t6 = -self.mem[(q + 1) as usize].int();
self.mem[t5].set_int(t6);
if self.mem[q as usize].lh() == MEM_MIN {
break 'done_on4;
}
q = self.mem[q as usize].rh();
}
}
let t7 = self.mem[(l + 1) as usize].lh() as usize;
let t8 = self.mem[q as usize].rh();
self.mem[t7].set_rh(t8);
let t9 = (self.mem[q as usize].rh() + 1) as usize;
let t10 = self.mem[(l + 1) as usize].lh();
self.mem[t9].set_lh(t10);
self.mem[l as usize].set_b0(KNOWN);
}
}
'done1_on1: {
if r == MEM_MIN {
if self.cur_type == KNOWN {
let t12 = (q + 1) as usize;
let t13 = self.mem[(q + 1) as usize].int() + self.cur_exp;
self.mem[t12].set_int(t13);
break 'done1_on1;
} else {
tt = self.cur_type;
if tt == INDEPENDENT {
pp = self.single_dependency(self.cur_exp);
} else {
pp = self.mem[(self.cur_exp + 1) as usize].rh();
}
}
} else {
if self.mem[r as usize].b0() == KNOWN {
let t14 = (q + 1) as usize;
let t15 = self.mem[(q + 1) as usize].int() + self.mem[(r + 1) as usize].int();
self.mem[t14].set_int(t15);
break 'done1_on1;
} else {
tt = self.mem[r as usize].b0();
if tt == INDEPENDENT {
pp = self.single_dependency(r);
} else {
pp = self.mem[(r + 1) as usize].rh();
}
}
}
if tt != INDEPENDENT {
copied = false;
} else {
copied = true;
tt = DEPENDENT;
}
self.watch_coefs = false;
if t == tt {
p = self.p_plus_q(p, pp, t);
} else {
if t == PROTO_DEPENDENT {
p = self.p_plus_fq(p, 65536, pp, PROTO_DEPENDENT, DEPENDENT);
} else {
q = p;
while self.mem[q as usize].lh() != MEM_MIN {
let t16 = self.round_fraction(self.mem[(q + 1) as usize].int());
let t17 = (q + 1) as usize;
self.mem[t17].set_int(t16);
q = self.mem[q as usize].rh();
}
t = PROTO_DEPENDENT;
p = self.p_plus_q(p, pp, t);
}
}
self.watch_coefs = true;
if copied {
self.flush_node_list(pp);
}
}
if self.mem[p as usize].lh() == MEM_MIN {
if self.mem[(p + 1) as usize].int().abs() > 64 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(897);
self.print(899);
self.print_scaled(self.mem[(p + 1) as usize].int());
self.print_char(41);
self.help_ptr = 2;
self.help_line[1] = 898;
self.help_line[0] = 896;
self.put_get_error();
} else {
if r == MEM_MIN {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(599);
self.help_ptr = 2;
self.help_line[1] = 600;
self.help_line[0] = 601;
self.put_get_error();
}
}
self.free_node(p, DEP_NODE_SIZE);
} else {
self.linear_eq(p, t);
if r == MEM_MIN {
if self.cur_type != KNOWN {
if self.mem[self.cur_exp as usize].b0() == KNOWN {
pp = self.cur_exp;
self.cur_exp = self.mem[(self.cur_exp + 1) as usize].int();
self.cur_type = KNOWN;
self.free_node(pp, VALUE_NODE_SIZE);
}
}
}
}
}

pub fn make_eq(&mut self, mut lhs: i32) {
let mut t: i32 = Default::default();
let mut v: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
'done_on1: {
'restart_again1: loop {
t = self.mem[lhs as usize].b0();
if t <= PAIR_TYPE {
v = self.mem[(lhs + 1) as usize].int();
}
match t {
2 | 4 | 6 | 9 | 11 => { // boolean_type, string_type, pen_type, path_type, picture_type
if self.cur_type == (t + UNKNOWN_TAG) {
self.nonlinear_eq(v, self.cur_exp, false);
self.unstash_cur_exp(self.cur_exp);
break 'done_on1;
} else {
if self.cur_type == t {
'not_found_on2: {
if self.cur_type <= STRING_TYPE {
if self.cur_type == STRING_TYPE {
if self.str_vs_str(v, self.cur_exp) != 0 {
break 'not_found_on2;
}
} else {
if v != self.cur_exp {
break 'not_found_on2;
}
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(599);
self.help_ptr = 2;
self.help_line[1] = 600;
self.help_line[0] = 601;
self.put_get_error();
break 'done_on1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(894);
self.help_ptr = 2;
self.help_line[1] = 895;
self.help_line[0] = 896;
self.put_get_error();
break 'done_on1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(897);
self.help_ptr = 2;
self.help_line[1] = 898;
self.help_line[0] = 896;
self.put_get_error();
break 'done_on1;
}
}
}
3 | 5 | 7 | 12 | 10 => { // unknown_boolean, unknown_string, unknown_pen, unknown_picture, unknown_path
if self.cur_type == (t - UNKNOWN_TAG) {
self.nonlinear_eq(self.cur_exp, lhs, true);
break 'done_on1;
} else {
if self.cur_type == t {
self.ring_merge(lhs, self.cur_exp);
break 'done_on1;
} else {
if self.cur_type == PAIR_TYPE {
if t == UNKNOWN_PATH {
self.pair_to_path();
continue 'restart_again1;
}
}
}
}
}
13 | 14 => { // transform_type, pair_type
if self.cur_type == t {
p = v + self.big_node_size[(t - TRANSFORM_TYPE) as usize];
q = self.mem[(self.cur_exp + 1) as usize].int() + self.big_node_size[(t - TRANSFORM_TYPE) as usize];
loop {
p = p - 2;
q = q - 2;
self.try_eq(p, q);
if p == v { break; } }
break 'done_on1;
}
}
16 | 17 | 18 | 19 => { // known, dependent, proto_dependent, independent
if self.cur_type >= KNOWN {
self.try_eq(lhs, MEM_MIN);
break 'done_on1;
}
}
1 => { // vacuous
}
_ => {
}
}
break; }
self.disp_err(lhs, 285);
self.disp_err(MEM_MIN, 891);
if self.mem[lhs as usize].b0() <= PAIR_TYPE {
self.print_type(self.mem[lhs as usize].b0());
} else {
self.print(341);
}
self.print_char(61);
if self.cur_type <= PAIR_TYPE {
self.print_type(self.cur_type);
} else {
self.print(341);
}
self.print_char(41);
self.help_ptr = 2;
self.help_line[1] = 892;
self.help_line[0] = 893;
self.put_get_error();
}
if self.arith_error {
self.clear_arith();
}
self.recycle_value(lhs);
self.free_node(lhs, VALUE_NODE_SIZE);
}

pub fn do_assignment(&mut self) {
let mut lhs: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
if self.cur_type != TOKEN_LIST {
self.disp_err(MEM_MIN, 883);
self.help_ptr = 2;
self.help_line[1] = 884;
self.help_line[0] = 885;
self.error();
self.do_equation();
} else {
lhs = self.cur_exp;
self.cur_type = VACUOUS;
self.get_x_next();
self.var_flag = ASSIGNMENT;
self.scan_expression();
if self.cur_cmd == EQUALS {
self.do_equation();
} else {
if self.cur_cmd == ASSIGNMENT {
self.do_assignment();
}
}
if self.internal[(TRACING_COMMANDS - 1) as usize] > 131072 {
self.begin_diagnostic();
self.print_nl(123);
if self.mem[lhs as usize].lh() > ((HASH_BASE + HASH_SIZE) + 12) {
self.slow_print(self.int_name[(self.mem[lhs as usize].lh() - ((HASH_BASE + HASH_SIZE) + 12) - 1) as usize]);
} else {
self.show_token_list(lhs, MEM_MIN, 1000, 0);
}
self.print(461);
self.print_exp(MEM_MIN, 0);
self.print_char(125);
self.end_diagnostic(false);
}
if self.mem[lhs as usize].lh() > ((HASH_BASE + HASH_SIZE) + 12) {
if self.cur_type == KNOWN {
let t3 = (self.mem[lhs as usize].lh() - ((HASH_BASE + HASH_SIZE) + 12) - 1) as usize;
let t4 = self.cur_exp;
self.internal[t3] = t4;
} else {
self.disp_err(MEM_MIN, 887);
self.slow_print(self.int_name[(self.mem[lhs as usize].lh() - ((HASH_BASE + HASH_SIZE) + 12) - 1) as usize]);
self.print(888);
self.help_ptr = 2;
self.help_line[1] = 889;
self.help_line[0] = 890;
self.put_get_error();
}
} else {
p = self.find_variable(lhs);
if p != MEM_MIN {
q = self.stash_cur_exp();
self.cur_type = self.und_type(p);
self.recycle_value(p);
let t7 = p as usize;
let t8 = self.cur_type;
self.mem[t7].set_b0(t8);
self.mem[(p + 1) as usize].set_int(MEM_MIN);
self.make_exp_copy(p);
p = self.stash_cur_exp();
self.unstash_cur_exp(q);
self.make_eq(p);
} else {
self.obliterated(lhs);
self.put_get_error();
}
}
self.flush_node_list(lhs);
}
}

pub fn do_equation(&mut self) {
let mut lhs: i32 = Default::default();
let mut p: i32 = Default::default();
lhs = self.stash_cur_exp();
self.get_x_next();
self.var_flag = ASSIGNMENT;
self.scan_expression();
if self.cur_cmd == EQUALS {
self.do_equation();
} else {
if self.cur_cmd == ASSIGNMENT {
self.do_assignment();
}
}
if self.internal[(TRACING_COMMANDS - 1) as usize] > 131072 {
self.begin_diagnostic();
self.print_nl(850);
self.print_exp(lhs, 0);
self.print(886);
self.print_exp(MEM_MIN, 0);
self.print(842);
self.end_diagnostic(false);
}
if self.cur_type == UNKNOWN_PATH {
if self.mem[lhs as usize].b0() == PAIR_TYPE {
p = self.stash_cur_exp();
self.unstash_cur_exp(lhs);
lhs = p;
}
}
self.make_eq(lhs);
}

pub fn do_type_declaration(&mut self) {
let mut t: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
if self.cur_mod >= TRANSFORM_TYPE {
t = self.cur_mod;
} else {
t = self.cur_mod + UNKNOWN_TAG;
}
loop {
p = self.scan_declared_variable();
self.flush_variable(self.eqtb[(self.mem[p as usize].lh() - 1) as usize].rh(), self.mem[p as usize].rh(), false);
q = self.find_variable(p);
if q != MEM_MIN {
self.mem[q as usize].set_b0(t);
self.mem[(q + 1) as usize].set_int(MEM_MIN);
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(900);
self.help_ptr = 2;
self.help_line[1] = 901;
self.help_line[0] = 902;
self.put_get_error();
}
self.flush_list(p);
if self.cur_cmd < COMMA {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(903);
self.help_ptr = 5;
self.help_line[4] = 904;
self.help_line[3] = 905;
self.help_line[2] = 906;
self.help_line[1] = 907;
self.help_line[0] = 908;
if self.cur_cmd == NUMERIC_TOKEN {
self.help_line[2] = 909;
}
self.put_get_error();
self.scanner_status = FLUSHING;
loop {
self.get_next();
if self.cur_cmd == STRING_TOKEN {
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
if self.str_ref[self.cur_mod as usize] > 1 {
let t11 = self.cur_mod as usize;
let t12 = self.str_ref[self.cur_mod as usize] - 1;
self.str_ref[t11] = t12;
} else {
self.flush_string(self.cur_mod);
}
}
}
if self.cur_cmd >= COMMA { break; } }
self.scanner_status = NORMAL;
}
if self.cur_cmd > COMMA { break; } }
}

pub fn do_random_seed(&mut self) {
self.get_x_next();
if self.cur_cmd != ASSIGNMENT {
self.missing_err(461);
self.help_ptr = 1;
self.help_line[0] = 914;
self.back_error();
}
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.disp_err(MEM_MIN, 915);
self.help_ptr = 2;
self.help_line[1] = 916;
self.help_line[0] = 917;
self.put_get_flush_error(0);
} else {
self.init_randoms(self.cur_exp);
if self.selector >= LOG_ONLY {
self.old_setting = self.selector;
self.selector = LOG_ONLY;
self.print_nl(918);
self.print_scaled(self.cur_exp);
self.print_char(125);
self.print_nl(285);
self.selector = self.old_setting;
}
}
}

pub fn do_protection(&mut self) {
let mut m: i32 = Default::default();
let mut t: i32 = Default::default();
m = self.cur_mod;
loop {
self.get_symbol();
t = self.eqtb[(self.cur_sym - 1) as usize].lh();
if m == 0 {
if t >= OUTER_TAG {
let t1 = (self.cur_sym - 1) as usize;
let t2 = t - OUTER_TAG;
self.eqtb[t1].set_lh(t2);
}
} else {
if t < OUTER_TAG {
let t3 = (self.cur_sym - 1) as usize;
let t4 = t + OUTER_TAG;
self.eqtb[t3].set_lh(t4);
}
}
self.get_x_next();
if self.cur_cmd != COMMA { break; } }
}

pub fn def_delims(&mut self) {
let mut l_delim: i32 = Default::default();
let mut r_delim: i32 = Default::default();
self.get_clear_symbol();
l_delim = self.cur_sym;
self.get_clear_symbol();
r_delim = self.cur_sym;
self.eqtb[(l_delim - 1) as usize].set_lh(LEFT_DELIMITER);
self.eqtb[(l_delim - 1) as usize].set_rh(r_delim);
self.eqtb[(r_delim - 1) as usize].set_lh(RIGHT_DELIMITER);
self.eqtb[(r_delim - 1) as usize].set_rh(l_delim);
self.get_x_next();
}

pub fn do_statement(&mut self) {
self.cur_type = VACUOUS;
self.get_x_next();
if self.cur_cmd > MAX_PRIMARY_COMMAND {
if self.cur_cmd < SEMICOLON {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(869);
self.print_cmd_mod(self.cur_cmd, self.cur_mod);
self.print_char(39);
self.help_ptr = 5;
self.help_line[4] = 870;
self.help_line[3] = 871;
self.help_line[2] = 872;
self.help_line[1] = 873;
self.help_line[0] = 874;
self.back_error();
self.get_x_next();
}
} else {
if self.cur_cmd > MAX_STATEMENT_COMMAND {
self.var_flag = ASSIGNMENT;
self.scan_expression();
if self.cur_cmd < END_GROUP {
if self.cur_cmd == EQUALS {
self.do_equation();
} else {
if self.cur_cmd == ASSIGNMENT {
self.do_assignment();
} else {
if self.cur_type == STRING_TYPE {
if self.internal[(TRACING_TITLES - 1) as usize] > 0 {
self.print_nl(285);
self.slow_print(self.cur_exp);
self.flush_terminal();
}
if self.internal[(PROOFING - 1) as usize] > 0 {
if self.output_file_name == 0 {
self.init_gf();
}
self.gf_string(1062, self.cur_exp);
}
} else {
if self.cur_type != VACUOUS {
self.disp_err(MEM_MIN, 879);
self.help_ptr = 3;
self.help_line[2] = 880;
self.help_line[1] = 881;
self.help_line[0] = 882;
self.put_get_error();
}
}
}
}
self.flush_cur_exp(0);
self.cur_type = VACUOUS;
}
} else {
if self.internal[(TRACING_COMMANDS - 1) as usize] > 0 {
self.show_cmd_mod(self.cur_cmd, self.cur_mod);
}
match self.cur_cmd {
30 => { // type_name
self.do_type_declaration();
}
16 => { // macro_def
if self.cur_mod > VAR_DEF {
self.make_op_def();
} else {
if self.cur_mod > END_DEF {
self.scan_def();
}
}
}
24 => { // random_seed
self.do_random_seed();
}
23 => { // mode_command
self.print_ln();
self.interaction = self.cur_mod;
if self.interaction == BATCH_MODE {
self.selector = NO_PRINT;
} else {
self.selector = TERM_ONLY;
}
if self.log_opened {
self.selector = self.selector + 2;
}
self.get_x_next();
}
21 => { // protection_command
self.do_protection();
}
27 => { // delimiters
self.def_delims();
}
12 => { // save_command
loop {
self.get_symbol();
self.save_variable(self.cur_sym);
self.get_x_next();
if self.cur_cmd != COMMA { break; } }
}
13 => { // interim_command
self.do_interim();
}
14 => { // let_command
self.do_let();
}
15 => { // new_internal
self.do_new_internal();
}
22 => { // show_command
self.do_show_whatever();
}
18 => { // add_to_command
self.do_add_to();
}
17 => { // ship_out_command
self.do_ship_out();
}
11 => { // display_command
self.do_display();
}
28 => { // open_window
self.do_open_window();
}
19 => { // cull_command
self.do_cull();
}
26 => { // every_job_command
self.get_symbol();
self.start_sym = self.cur_sym;
self.get_x_next();
}
25 => { // message_command
self.do_message();
}
20 => { // tfm_command
self.do_tfm_command();
}
29 => { // special_command
self.do_special();
}
_ => {
}
}
self.cur_type = VACUOUS;
}
}
if self.cur_cmd < SEMICOLON {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(875);
self.help_ptr = 6;
self.help_line[5] = 876;
self.help_line[4] = 877;
self.help_line[3] = 878;
self.help_line[2] = 872;
self.help_line[1] = 873;
self.help_line[0] = 874;
self.back_error();
self.scanner_status = FLUSHING;
loop {
self.get_next();
if self.cur_cmd == STRING_TOKEN {
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
if self.str_ref[self.cur_mod as usize] > 1 {
let t15 = self.cur_mod as usize;
let t16 = self.str_ref[self.cur_mod as usize] - 1;
self.str_ref[t15] = t16;
} else {
self.flush_string(self.cur_mod);
}
}
}
if self.cur_cmd > COMMA { break; } }
self.scanner_status = NORMAL;
}
self.error_count = 0;
}

pub fn do_interim(&mut self) {
self.get_x_next();
if self.cur_cmd != INTERNAL_QUANTITY {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(924);
if self.cur_sym == 0 {
self.print(929);
} else {
self.slow_print(self.hash[(self.cur_sym - 1) as usize].rh());
}
self.print(930);
self.help_ptr = 1;
self.help_line[0] = 931;
self.back_error();
} else {
self.save_internal(self.cur_mod);
self.back_input();
}
self.do_statement();
}

pub fn do_let(&mut self) {
let mut l: i32 = Default::default();
self.get_symbol();
l = self.cur_sym;
self.get_x_next();
if self.cur_cmd != EQUALS {
if self.cur_cmd != ASSIGNMENT {
self.missing_err(61);
self.help_ptr = 3;
self.help_line[2] = 932;
self.help_line[1] = 672;
self.help_line[0] = 933;
self.back_error();
}
}
self.get_symbol();
match self.cur_cmd {
10 | 53 | 44 | 49 => { // defined_macro, secondary_primary_macro, tertiary_secondary_macro, expression_tertiary_macro
let t4 = self.cur_mod as usize;
let t5 = self.mem[self.cur_mod as usize].lh() + 1;
self.mem[t4].set_lh(t5);
}
_ => {
}
}
self.clear_symbol(l, false);
let t6 = (l - 1) as usize;
let t7 = self.cur_cmd;
self.eqtb[t6].set_lh(t7);
if self.cur_cmd == TAG_TOKEN {
self.eqtb[(l - 1) as usize].set_rh(MEM_MIN);
} else {
let t9 = (l - 1) as usize;
let t10 = self.cur_mod;
self.eqtb[t9].set_rh(t10);
}
self.get_x_next();
}

pub fn do_new_internal(&mut self) {
loop {
if self.int_ptr == MAX_INTERNAL {
self.overflow(934, MAX_INTERNAL);
}
self.get_clear_symbol();
self.int_ptr = self.int_ptr + 1;
let t1 = (self.cur_sym - 1) as usize;
self.eqtb[t1].set_lh(INTERNAL_QUANTITY);
let t2 = (self.cur_sym - 1) as usize;
let t3 = self.int_ptr;
self.eqtb[t2].set_rh(t3);
let t4 = (self.int_ptr - 1) as usize;
let t5 = self.hash[(self.cur_sym - 1) as usize].rh();
self.int_name[t4] = t5;
let t6 = (self.int_ptr - 1) as usize;
self.internal[t6] = 0;
self.get_x_next();
if self.cur_cmd != COMMA { break; } }
}

pub fn do_show(&mut self) {
loop {
self.get_x_next();
self.scan_expression();
self.print_nl(765);
self.print_exp(MEM_MIN, 2);
self.flush_cur_exp(0);
if self.cur_cmd != COMMA { break; } }
}

pub fn disp_token(&mut self) {
self.print_nl(940);
if self.cur_sym == 0 {
if self.cur_cmd == NUMERIC_TOKEN {
self.print_scaled(self.cur_mod);
} else {
if self.cur_cmd == CAPSULE_TOKEN {
self.g_pointer = self.cur_mod;
self.print_capsule();
} else {
self.print_char(34);
self.slow_print(self.cur_mod);
self.print_char(34);
if self.str_ref[self.cur_mod as usize] < MAX_STR_REF {
if self.str_ref[self.cur_mod as usize] > 1 {
let t1 = self.cur_mod as usize;
let t2 = self.str_ref[self.cur_mod as usize] - 1;
self.str_ref[t1] = t2;
} else {
self.flush_string(self.cur_mod);
}
}
}
}
} else {
self.slow_print(self.hash[(self.cur_sym - 1) as usize].rh());
self.print_char(61);
if self.eqtb[(self.cur_sym - 1) as usize].lh() >= OUTER_TAG {
self.print(941);
}
self.print_cmd_mod(self.cur_cmd, self.cur_mod);
if self.cur_cmd == DEFINED_MACRO {
self.print_ln();
self.show_macro(self.cur_mod, MEM_MIN, 100000);
}
}
}

pub fn do_show_token(&mut self) {
loop {
self.get_next();
self.disp_token();
self.get_x_next();
if self.cur_cmd != COMMA { break; } }
}

pub fn do_show_stats(&mut self) {
self.print_nl(950);
self.print_int(self.var_used);
self.print_char(38);
self.print_int(self.dyn_used);
if false {
self.print(358);
}
self.print(558);
self.print_int((self.hi_mem_min - self.lo_mem_max) - 1);
self.print(951);
self.print_ln();
self.print_nl(952);
self.print_int(self.str_ptr - self.init_str_ptr);
self.print_char(38);
self.print_int(self.pool_ptr - self.init_pool_ptr);
self.print(558);
self.print_int(MAX_STRINGS - self.max_str_ptr);
self.print_char(38);
self.print_int(POOL_SIZE - self.max_pool_ptr);
self.print(951);
self.print_ln();
self.get_x_next();
}

pub fn disp_var(&mut self, mut p: i32) {
let mut q: i32 = Default::default();
let mut n: i32 = Default::default();
if self.mem[p as usize].b0() == STRUCTURED {
q = self.mem[(p + 1) as usize].lh();
loop {
self.disp_var(q);
q = self.mem[q as usize].rh();
if q == ((((MEM_MIN + 3) + 10) + 2) + 2) { break; } }
q = self.mem[(p + 1) as usize].rh();
while self.mem[q as usize].b1() == SUBSCR {
self.disp_var(q);
q = self.mem[q as usize].rh();
}
} else {
if self.mem[p as usize].b0() >= UNSUFFIXED_MACRO {
self.print_nl(285);
self.print_variable_name(p);
if self.mem[p as usize].b0() > UNSUFFIXED_MACRO {
self.print(664);
}
self.print(953);
if self.file_offset >= (MAX_PRINT_LINE - 20) {
n = 5;
} else {
n = (MAX_PRINT_LINE - self.file_offset) - 15;
}
self.show_macro(self.mem[(p + 1) as usize].int(), MEM_MIN, n);
} else {
if self.mem[p as usize].b0() != UNDEFINED {
self.print_nl(285);
self.print_variable_name(p);
self.print_char(61);
self.print_exp(p, 0);
}
}
}
}

pub fn do_show_var(&mut self) {
loop {
self.get_next();
'done_on1: {
if self.cur_sym > 0 {
if self.cur_sym <= ((HASH_BASE + HASH_SIZE) + 12) {
if self.cur_cmd == TAG_TOKEN {
if self.cur_mod != MEM_MIN {
self.disp_var(self.cur_mod);
break 'done_on1;
}
}
}
}
self.disp_token();
}
self.get_x_next();
if self.cur_cmd != COMMA { break; } }
}

pub fn do_show_dependencies(&mut self) {
let mut p: i32 = Default::default();
p = self.mem[((MEM_MIN + 3) + 10) as usize].rh();
while p != ((MEM_MIN + 3) + 10) {
if self.interesting(p) {
self.print_nl(285);
self.print_variable_name(p);
if self.mem[p as usize].b0() == DEPENDENT {
self.print_char(61);
} else {
self.print(768);
}
self.print_dependency(self.mem[(p + 1) as usize].rh(), self.mem[p as usize].b0());
}
p = self.mem[(p + 1) as usize].rh();
while self.mem[p as usize].lh() != MEM_MIN {
p = self.mem[p as usize].rh();
}
p = self.mem[p as usize].rh();
}
self.get_x_next();
}

pub fn do_show_whatever(&mut self) {
if self.interaction == ERROR_STOP_MODE {
}
match self.cur_mod {
0 => { // show_token_code
self.do_show_token();
}
1 => { // show_stats_code
self.do_show_stats();
}
2 => { // show_code
self.do_show();
}
3 => { // show_var_code
self.do_show_var();
}
4 => { // show_dependencies_code
self.do_show_dependencies();
}
_ => {
}
}
if self.internal[(SHOWSTOPPING - 1) as usize] > 0 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(954);
if self.interaction < ERROR_STOP_MODE {
self.help_ptr = 0;
self.error_count = self.error_count - 1;
} else {
self.help_ptr = 1;
self.help_line[0] = 955;
}
if self.cur_cmd == SEMICOLON {
self.error();
} else {
self.put_get_error();
}
}
}

pub fn scan_with(&mut self) -> bool {
let mut result: bool = Default::default();
let mut t: i32 = Default::default();
let mut result: bool = Default::default();
t = self.cur_mod;
self.cur_type = VACUOUS;
self.get_x_next();
self.scan_expression();
result = false;
if self.cur_type != t {
self.disp_err(MEM_MIN, 963);
self.help_ptr = 2;
self.help_line[1] = 964;
self.help_line[0] = 965;
if t == PEN_TYPE {
self.help_line[1] = 966;
}
self.put_get_flush_error(0);
} else {
if self.cur_type == PEN_TYPE {
result = true;
} else {
self.cur_exp = self.round_unscaled(self.cur_exp);
if (self.cur_exp.abs() < 4) && (self.cur_exp != 0) {
result = true;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(967);
self.help_ptr = 1;
self.help_line[0] = 965;
self.put_get_flush_error(0);
}
}
}
result = result;
result }

pub fn find_edges_var(&mut self, mut t: i32) {
let mut p: i32 = Default::default();
p = self.find_variable(t);
self.cur_edges = MEM_MIN;
if p == MEM_MIN {
self.obliterated(t);
self.put_get_error();
} else {
if self.mem[p as usize].b0() != PICTURE_TYPE {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(790);
self.show_token_list(t, MEM_MIN, 1000, 0);
self.print(968);
self.print_type(self.mem[p as usize].b0());
self.print_char(41);
self.help_ptr = 2;
self.help_line[1] = 969;
self.help_line[0] = 970;
self.put_get_error();
} else {
self.cur_edges = self.mem[(p + 1) as usize].int();
}
}
self.flush_node_list(t);
}

pub fn do_add_to(&mut self) {
let mut lhs: i32 = Default::default();
let mut rhs: i32 = Default::default();
let mut w: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut add_to_type: i32 = Default::default();
self.get_x_next();
self.var_flag = THING_TO_ADD;
self.scan_primary();
if self.cur_type != TOKEN_LIST {
self.disp_err(MEM_MIN, 971);
self.help_ptr = 4;
self.help_line[3] = 972;
self.help_line[2] = 973;
self.help_line[1] = 974;
self.help_line[0] = 970;
self.put_get_flush_error(0);
} else {
lhs = self.cur_exp;
add_to_type = self.cur_mod;
self.cur_type = VACUOUS;
self.get_x_next();
self.scan_expression();
if add_to_type == ALSO_CODE {
self.find_edges_var(lhs);
if self.cur_edges == MEM_MIN {
self.flush_cur_exp(0);
} else {
if self.cur_type != PICTURE_TYPE {
self.disp_err(MEM_MIN, 975);
self.help_ptr = 2;
self.help_line[1] = 976;
self.help_line[0] = 970;
self.put_get_flush_error(0);
} else {
self.merge_edges(self.cur_exp);
self.flush_cur_exp(0);
}
}
} else {
if self.cur_type == PAIR_TYPE {
self.pair_to_path();
}
if self.cur_type != PATH_TYPE {
self.disp_err(MEM_MIN, 975);
self.help_ptr = 2;
self.help_line[1] = 977;
self.help_line[0] = 970;
self.put_get_flush_error(0);
self.flush_token_list(lhs);
} else {
rhs = self.cur_exp;
w = 1;
self.cur_pen = MEM_MIN + 3;
while self.cur_cmd == WITH_OPTION {
if self.scan_with() {
if self.cur_type == KNOWN {
w = self.cur_exp;
} else {
if self.mem[self.cur_pen as usize].lh() == MEM_MIN {
self.toss_pen(self.cur_pen);
} else {
let t9 = self.cur_pen as usize;
let t10 = self.mem[self.cur_pen as usize].lh() - 1;
self.mem[t9].set_lh(t10);
}
self.cur_pen = self.cur_exp;
}
}
}
self.find_edges_var(lhs);
if self.cur_edges == MEM_MIN {
self.toss_knot_list(rhs);
} else {
lhs = MEM_MIN;
self.cur_path_type = add_to_type;
'not_found_on11: {
if self.mem[rhs as usize].b0() == ENDPOINT {
if self.cur_path_type == DOUBLE_PATH_CODE {
if self.mem[rhs as usize].rh() == rhs {
let t12 = (rhs + 5) as usize;
let t13 = self.mem[(rhs + 1) as usize].int();
self.mem[t12].set_int(t13);
let t14 = (rhs + 6) as usize;
let t15 = self.mem[(rhs + 2) as usize].int();
self.mem[t14].set_int(t15);
let t16 = (rhs + 3) as usize;
let t17 = self.mem[(rhs + 1) as usize].int();
self.mem[t16].set_int(t17);
let t18 = (rhs + 4) as usize;
let t19 = self.mem[(rhs + 2) as usize].int();
self.mem[t18].set_int(t19);
self.mem[rhs as usize].set_b0(EXPLICIT);
self.mem[rhs as usize].set_b1(EXPLICIT);
} else {
p = self.htap_ypoc(rhs);
q = self.mem[p as usize].rh();
let t22 = (self.path_tail + 5) as usize;
let t23 = self.mem[(q + 5) as usize].int();
self.mem[t22].set_int(t23);
let t24 = (self.path_tail + 6) as usize;
let t25 = self.mem[(q + 6) as usize].int();
self.mem[t24].set_int(t25);
let t26 = self.path_tail as usize;
let t27 = self.mem[q as usize].b1();
self.mem[t26].set_b1(t27);
let t28 = self.path_tail as usize;
let t29 = self.mem[q as usize].rh();
self.mem[t28].set_rh(t29);
self.free_node(q, KNOT_NODE_SIZE);
let t30 = (p + 5) as usize;
let t31 = self.mem[(rhs + 5) as usize].int();
self.mem[t30].set_int(t31);
let t32 = (p + 6) as usize;
let t33 = self.mem[(rhs + 6) as usize].int();
self.mem[t32].set_int(t33);
let t34 = p as usize;
let t35 = self.mem[rhs as usize].b1();
self.mem[t34].set_b1(t35);
let t36 = p as usize;
let t37 = self.mem[rhs as usize].rh();
self.mem[t36].set_rh(t37);
self.free_node(rhs, KNOT_NODE_SIZE);
rhs = p;
}
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(978);
self.help_ptr = 2;
self.help_line[1] = 979;
self.help_line[0] = 970;
self.put_get_error();
self.toss_knot_list(rhs);
break 'not_found_on11;
}
} else {
if self.cur_path_type == DOUBLE_PATH_CODE {
lhs = self.htap_ypoc(rhs);
}
}
self.cur_wt = w;
rhs = self.make_spec(rhs, self.mem[(self.cur_pen + 9) as usize].int(), self.internal[(TRACING_SPECS - 1) as usize]);
'done_on11: {
if self.turning_number <= 0 {
if self.cur_path_type != DOUBLE_PATH_CODE {
if self.internal[(TURNING_CHECK - 1) as usize] > 0 {
if (self.turning_number < 0) && (self.mem[self.cur_pen as usize].rh() == MEM_MIN) {
self.cur_wt = -self.cur_wt;
} else {
if self.turning_number == 0 {
if (self.internal[(TURNING_CHECK - 1) as usize] <= 65536) && (self.mem[self.cur_pen as usize].rh() == MEM_MIN) {
break 'done_on11;
} else {
self.print_strange(980);
}
} else {
self.print_strange(981);
}
self.help_ptr = 3;
self.help_line[2] = 982;
self.help_line[1] = 983;
self.help_line[0] = 984;
self.put_get_error();
}
}
}
}
}
if self.mem[(self.cur_pen + 9) as usize].int() == 0 {
self.fill_spec(rhs);
} else {
self.fill_envelope(rhs);
}
if lhs != MEM_MIN {
self.rev_turns = true;
lhs = self.make_spec(lhs, self.mem[(self.cur_pen + 9) as usize].int(), self.internal[(TRACING_SPECS - 1) as usize]);
self.rev_turns = false;
if self.mem[(self.cur_pen + 9) as usize].int() == 0 {
self.fill_spec(lhs);
} else {
self.fill_envelope(lhs);
}
}
}
}
if self.mem[self.cur_pen as usize].lh() == MEM_MIN {
self.toss_pen(self.cur_pen);
} else {
let t43 = self.cur_pen as usize;
let t44 = self.mem[self.cur_pen as usize].lh() - 1;
self.mem[t43].set_lh(t44);
}
}
}
}
}

pub fn tfm_check(&mut self, mut m: i32) -> i32 {
let mut result: i32 = Default::default();
if self.internal[(m - 1) as usize].abs() >= 134217728 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(1001);
self.print(self.int_name[(m - 1) as usize]);
self.print(1002);
self.help_ptr = 1;
self.help_line[0] = 1003;
self.put_get_error();
if self.internal[(m - 1) as usize] > 0 {
result = 134217728 - 1;
} else {
result = 1 - 134217728;
}
} else {
result = self.internal[(m - 1) as usize];
}
result }

pub fn do_ship_out(&mut self) {
let mut c: i32 = Default::default();
self.get_x_next();
self.var_flag = SEMICOLON;
self.scan_expression();
'exit_on1: {
if self.cur_type != TOKEN_LIST {
if self.cur_type == PICTURE_TYPE {
self.cur_edges = self.cur_exp;
} else {
self.disp_err(MEM_MIN, 971);
self.help_ptr = 4;
self.help_line[3] = 972;
self.help_line[2] = 973;
self.help_line[1] = 974;
self.help_line[0] = 970;
self.put_get_flush_error(0);
break 'exit_on1;
}
} else {
self.find_edges_var(self.cur_exp);
self.cur_type = VACUOUS;
}
if self.cur_edges != MEM_MIN {
c = self.round_unscaled(self.internal[(CHAR_CODE - 1) as usize]) % 256;
if c < 0 {
c = c + 256;
}
if c < self.bc {
self.bc = c;
}
if c > self.ec {
self.ec = c;
}
self.char_exists[c as usize] = true;
let t7 = c as usize;
let t8 = self.internal[(CHAR_DX - 1) as usize];
self.gf_dx[t7] = t8;
let t9 = c as usize;
let t10 = self.internal[(CHAR_DY - 1) as usize];
self.gf_dy[t9] = t10;
let t11 = self.tfm_check(CHAR_WD);
let t12 = c as usize;
self.tfm_width[t12] = t11;
let t13 = self.tfm_check(CHAR_HT);
let t14 = c as usize;
self.tfm_height[t14] = t13;
let t15 = self.tfm_check(CHAR_DP);
let t16 = c as usize;
self.tfm_depth[t16] = t15;
let t17 = self.tfm_check(CHAR_IC);
let t18 = c as usize;
self.tfm_ital_corr[t18] = t17;
if self.internal[(PROOFING - 1) as usize] >= 0 {
self.ship_out(c);
}
}
self.flush_cur_exp(0);
}
}

pub fn do_display(&mut self) {
let mut e: i32 = Default::default();
self.get_x_next();
self.var_flag = IN_WINDOW;
self.scan_primary();
'exit_on1: {
if self.cur_type != TOKEN_LIST {
self.disp_err(MEM_MIN, 971);
self.help_ptr = 4;
self.help_line[3] = 972;
self.help_line[2] = 973;
self.help_line[1] = 974;
self.help_line[0] = 970;
self.put_get_flush_error(0);
} else {
e = self.cur_exp;
self.cur_type = VACUOUS;
self.get_x_next();
self.scan_expression();
'common_ending_on6: {
if self.cur_type != KNOWN {
break 'common_ending_on6;
}
self.cur_exp = self.round_unscaled(self.cur_exp);
'not_found_on6: {
if self.cur_exp < 0 {
break 'not_found_on6;
}
if self.cur_exp > 15 {
break 'not_found_on6;
}
if !self.window_open[self.cur_exp as usize] {
break 'not_found_on6;
}
self.find_edges_var(e);
if self.cur_edges != MEM_MIN {
self.disp_edges(self.cur_exp);
}
break 'exit_on1;
}
self.cur_exp = self.cur_exp * 65536;
}
self.disp_err(MEM_MIN, 985);
self.help_ptr = 1;
self.help_line[0] = 986;
self.put_get_flush_error(0);
self.flush_token_list(e);
}
}
}

pub fn get_pair(&mut self, mut c: i32) -> bool {
let mut result: bool = Default::default();
let mut p: i32 = Default::default();
let mut b: bool = Default::default();
if self.cur_cmd != c {
result = false;
} else {
self.get_x_next();
self.scan_expression();
if self.nice_pair(self.cur_exp, self.cur_type) {
p = self.mem[(self.cur_exp + 1) as usize].int();
self.cur_x = self.mem[(p + 1) as usize].int();
self.cur_y = self.mem[((p + 2) + 1) as usize].int();
b = true;
} else {
b = false;
}
self.flush_cur_exp(0);
result = b;
}
result }

pub fn do_open_window(&mut self) {
let mut k: i32 = Default::default();
let mut r0: i32 = Default::default();
let mut c0: i32 = Default::default();
let mut r1: i32 = Default::default();
let mut c1: i32 = Default::default();
self.get_x_next();
self.scan_expression();
'exit_on1: {
'not_found_on1: {
if self.cur_type != KNOWN {
break 'not_found_on1;
}
k = self.round_unscaled(self.cur_exp);
if k < 0 {
break 'not_found_on1;
}
if k > 15 {
break 'not_found_on1;
}
if !self.get_pair(FROM_TOKEN) {
break 'not_found_on1;
}
r0 = self.cur_x;
c0 = self.cur_y;
if !self.get_pair(TO_TOKEN) {
break 'not_found_on1;
}
r1 = self.cur_x;
c1 = self.cur_y;
if !self.get_pair(AT_TOKEN) {
break 'not_found_on1;
}
self.open_a_window(k, r0, c0, r1, c1, self.cur_x, self.cur_y);
break 'exit_on1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(987);
self.help_ptr = 2;
self.help_line[1] = 988;
self.help_line[0] = 989;
self.put_get_error();
}
}

pub fn do_cull(&mut self) {
let mut e: i32 = Default::default();
let mut keeping: i32 = Default::default();
let mut w: i32 = Default::default();
let mut w_in: i32 = Default::default();
let mut w_out: i32 = Default::default();
w = 1;
self.get_x_next();
self.var_flag = CULL_OP;
self.scan_primary();
'exit_on1: {
if self.cur_type != TOKEN_LIST {
self.disp_err(MEM_MIN, 971);
self.help_ptr = 4;
self.help_line[3] = 972;
self.help_line[2] = 973;
self.help_line[1] = 974;
self.help_line[0] = 970;
self.put_get_flush_error(0);
} else {
e = self.cur_exp;
self.cur_type = VACUOUS;
keeping = self.cur_mod;
'not_found_on6: {
if !self.get_pair(CULL_OP) {
break 'not_found_on6;
}
while (self.cur_cmd == WITH_OPTION) && (self.cur_mod == KNOWN) {
if self.scan_with() {
w = self.cur_exp;
}
}
if self.cur_x > self.cur_y {
break 'not_found_on6;
}
if keeping == DROP_CODE {
if (self.cur_x > 0) || (self.cur_y < 0) {
break 'not_found_on6;
}
w_out = w;
w_in = 0;
} else {
if (self.cur_x <= 0) && (self.cur_y >= 0) {
break 'not_found_on6;
}
w_out = 0;
w_in = w;
}
self.find_edges_var(e);
if self.cur_edges != MEM_MIN {
{ let t7 = self.floor_unscaled((self.cur_x + 65536) - 1); let t8 = self.floor_unscaled(self.cur_y); let t9 = w_out; let t10 = w_in; self.cull_edges(t7, t8, t9, t10) };
}
break 'exit_on1;
}
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(990);
self.help_ptr = 1;
self.help_line[0] = 991;
self.put_get_error();
self.flush_token_list(e);
}
}
}

pub fn do_message(&mut self) {
let mut m: i32 = Default::default();
m = self.cur_mod;
self.get_x_next();
self.scan_expression();
if self.cur_type != STRING_TYPE {
self.disp_err(MEM_MIN, 699);
self.help_ptr = 1;
self.help_line[0] = 995;
self.put_get_error();
} else {
match m {
0 => { // message_code
self.print_nl(285);
self.slow_print(self.cur_exp);
}
1 => { // err_message_code
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(285);
self.slow_print(self.cur_exp);
if self.err_help != 0 {
self.use_err_help = true;
} else {
if self.long_help_seen {
self.help_ptr = 1;
self.help_line[0] = 996;
} else {
if self.interaction < ERROR_STOP_MODE {
self.long_help_seen = true;
}
self.help_ptr = 4;
self.help_line[3] = 997;
self.help_line[2] = 998;
self.help_line[1] = 999;
self.help_line[0] = 1000;
}
}
self.put_get_error();
self.use_err_help = false;
}
2 => { // err_help_code
if self.err_help != 0 {
if self.str_ref[self.err_help as usize] < MAX_STR_REF {
if self.str_ref[self.err_help as usize] > 1 {
let t7 = self.err_help as usize;
let t8 = self.str_ref[self.err_help as usize] - 1;
self.str_ref[t7] = t8;
} else {
self.flush_string(self.err_help);
}
}
}
if (self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]) == 0 {
self.err_help = 0;
} else {
self.err_help = self.cur_exp;
if self.str_ref[self.err_help as usize] < MAX_STR_REF {
let t9 = self.err_help as usize;
let t10 = self.str_ref[self.err_help as usize] + 1;
self.str_ref[t9] = t10;
}
}
}
_ => {
}
}
}
self.flush_cur_exp(0);
}

pub fn get_code(&mut self) -> i32 {
let mut result: i32 = Default::default();
let mut c: i32 = Default::default();
self.get_x_next();
self.scan_expression();
'found_on1: {
if self.cur_type == KNOWN {
c = self.round_unscaled(self.cur_exp);
if c >= 0 {
if c < 256 {
break 'found_on1;
}
}
} else {
if self.cur_type == STRING_TYPE {
if (self.str_start[(self.cur_exp + 1) as usize] - self.str_start[self.cur_exp as usize]) == 1 {
c = i32::from(self.str_pool[self.str_start[self.cur_exp as usize] as usize]);
break 'found_on1;
}
}
}
self.disp_err(MEM_MIN, 1009);
self.help_ptr = 2;
self.help_line[1] = 1010;
self.help_line[0] = 1011;
self.put_get_flush_error(0);
c = 0;
}
result = c;
result }

pub fn set_tag(&mut self, mut c: i32, mut t: i32, mut r: i32) {
if self.char_tag[c as usize] == NO_TAG {
self.char_tag[c as usize] = t;
self.char_remainder[c as usize] = r;
if t == LIG_TAG {
self.label_ptr = self.label_ptr + 1;
let t3 = self.label_ptr as usize;
self.label_loc[t3] = r;
let t4 = (self.label_ptr - 1) as usize;
let t5 = (c) as u8;
self.label_char[t4] = t5;
}
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(1012);
if (c > 32) && (c < 127) {
self.print(c);
} else {
if c == 256 {
self.print(1013);
} else {
self.print(1014);
self.print_int(c);
}
}
self.print(1015);
match self.char_tag[c as usize] {
1 => { // lig_tag
self.print(1016);
}
2 => { // list_tag
self.print(1017);
}
3 => { // ext_tag
self.print(1006);
}
_ => {
}
}
self.help_ptr = 2;
self.help_line[1] = 1018;
self.help_line[0] = 970;
self.put_get_error();
}
}

pub fn do_tfm_command(&mut self) {
let mut c: i32 = Default::default();
let mut cc: i32 = Default::default();
let mut k: i32 = Default::default();
let mut j: i32 = Default::default();
match self.cur_mod {
0 => { // char_list_code
c = self.get_code();
while self.cur_cmd == COLON {
cc = self.get_code();
self.set_tag(c, LIST_TAG, cc);
c = cc;
}
}
1 => { // lig_table_code
self.lk_started = false;
'done_on1: {
'continue_again1: loop {
self.get_x_next();
if (self.cur_cmd == SKIP_TO) && self.lk_started {
c = self.get_code();
if (self.nl - self.skip_table[c as usize]) > 128 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(1035);
self.help_ptr = 1;
self.help_line[0] = 1036;
self.error();
self.ll = self.skip_table[c as usize];
loop {
self.lll = self.lig_kern[self.ll as usize].b0() - MIN_QUARTERWORD;
let t3 = self.ll as usize;
self.lig_kern[t3].set_b0(STOP_FLAG);
self.ll = self.ll - self.lll;
if self.lll == 0 { break; } }
self.skip_table[c as usize] = LIG_TABLE_SIZE;
}
if self.skip_table[c as usize] == LIG_TABLE_SIZE {
let t5 = (self.nl - 1) as usize;
let t6 = 0 + MIN_QUARTERWORD;
self.lig_kern[t5].set_b0(t6);
} else {
let t7 = (self.nl - 1) as usize;
let t8 = ((self.nl - self.skip_table[c as usize]) - 1) + MIN_QUARTERWORD;
self.lig_kern[t7].set_b0(t8);
}
let t9 = c as usize;
let t10 = self.nl - 1;
self.skip_table[t9] = t10;
break 'done_on1;
}
if self.cur_cmd == BCHAR_LABEL {
c = 256;
self.cur_cmd = COLON;
} else {
self.back_input();
c = self.get_code();
}
if (self.cur_cmd == COLON) || (self.cur_cmd == DOUBLE_COLON) {
if self.cur_cmd == COLON {
if c == 256 {
self.bch_label = self.nl;
} else {
self.set_tag(c, LIG_TAG, self.nl);
}
} else {
if self.skip_table[c as usize] < LIG_TABLE_SIZE {
self.ll = self.skip_table[c as usize];
self.skip_table[c as usize] = LIG_TABLE_SIZE;
loop {
self.lll = self.lig_kern[self.ll as usize].b0() - MIN_QUARTERWORD;
if (self.nl - self.ll) > 128 {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(1035);
self.help_ptr = 1;
self.help_line[0] = 1036;
self.error();
self.ll = self.ll;
loop {
self.lll = self.lig_kern[self.ll as usize].b0() - MIN_QUARTERWORD;
let t13 = self.ll as usize;
self.lig_kern[t13].set_b0(STOP_FLAG);
self.ll = self.ll - self.lll;
if self.lll == 0 { break; } }
continue 'continue_again1;
}
let t14 = self.ll as usize;
let t15 = ((self.nl - self.ll) - 1) + MIN_QUARTERWORD;
self.lig_kern[t14].set_b0(t15);
self.ll = self.ll - self.lll;
if self.lll == 0 { break; } }
}
}
continue 'continue_again1;
}
if self.cur_cmd == LIG_KERN_TOKEN {
let t16 = self.nl as usize;
let t17 = c + MIN_QUARTERWORD;
self.lig_kern[t16].set_b1(t17);
let t18 = self.nl as usize;
let t19 = 0 + MIN_QUARTERWORD;
self.lig_kern[t18].set_b0(t19);
if self.cur_mod < 128 {
let t20 = self.nl as usize;
let t21 = self.cur_mod + MIN_QUARTERWORD;
self.lig_kern[t20].set_b2(t21);
let t22 = self.get_code() + MIN_QUARTERWORD;
let t23 = self.nl as usize;
self.lig_kern[t23].set_b3(t22);
} else {
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.disp_err(MEM_MIN, 1037);
self.help_ptr = 2;
self.help_line[1] = 1038;
self.help_line[0] = 309;
self.put_get_flush_error(0);
}
let t26 = self.nk as usize;
let t27 = self.cur_exp;
self.kern[t26] = t27;
k = 0;
while self.kern[k as usize] != self.cur_exp {
k = k + 1;
}
if k == self.nk {
if self.nk == MAX_KERNS {
self.overflow(1034, MAX_KERNS);
}
self.nk = self.nk + 1;
}
let t28 = self.nl as usize;
let t29 = KERN_FLAG + (k / 256);
self.lig_kern[t28].set_b2(t29);
let t30 = self.nl as usize;
let t31 = (k % 256) + MIN_QUARTERWORD;
self.lig_kern[t30].set_b3(t31);
}
self.lk_started = true;
} else {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(1023);
self.help_ptr = 1;
self.help_line[0] = 1024;
self.back_error();
let t33 = self.nl as usize;
let t34 = 0 + MIN_QUARTERWORD;
self.lig_kern[t33].set_b1(t34);
let t35 = self.nl as usize;
let t36 = 0 + MIN_QUARTERWORD;
self.lig_kern[t35].set_b2(t36);
let t37 = self.nl as usize;
let t38 = 0 + MIN_QUARTERWORD;
self.lig_kern[t37].set_b3(t38);
let t39 = self.nl as usize;
let t40 = STOP_FLAG + 1;
self.lig_kern[t39].set_b0(t40);
}
if self.nl == LIG_TABLE_SIZE {
self.overflow(1025, LIG_TABLE_SIZE);
}
self.nl = self.nl + 1;
if self.cur_cmd == COMMA {
continue 'continue_again1;
}
break; }
if self.lig_kern[(self.nl - 1) as usize].b0() < STOP_FLAG {
let t41 = (self.nl - 1) as usize;
self.lig_kern[t41].set_b0(STOP_FLAG);
}
}
}
2 => { // extensible_code
if self.ne == 256 {
self.overflow(1006, 256);
}
c = self.get_code();
self.set_tag(c, EXT_TAG, self.ne);
if self.cur_cmd != COLON {
self.missing_err(58);
self.help_ptr = 1;
self.help_line[0] = 1039;
self.back_error();
}
let t43 = self.get_code() + MIN_QUARTERWORD;
let t44 = self.ne as usize;
self.exten[t44].set_b0(t43);
if self.cur_cmd != COMMA {
self.missing_err(44);
self.help_ptr = 1;
self.help_line[0] = 1039;
self.back_error();
}
let t46 = self.get_code() + MIN_QUARTERWORD;
let t47 = self.ne as usize;
self.exten[t47].set_b1(t46);
if self.cur_cmd != COMMA {
self.missing_err(44);
self.help_ptr = 1;
self.help_line[0] = 1039;
self.back_error();
}
let t49 = self.get_code() + MIN_QUARTERWORD;
let t50 = self.ne as usize;
self.exten[t50].set_b2(t49);
if self.cur_cmd != COMMA {
self.missing_err(44);
self.help_ptr = 1;
self.help_line[0] = 1039;
self.back_error();
}
let t52 = self.get_code() + MIN_QUARTERWORD;
let t53 = self.ne as usize;
self.exten[t53].set_b3(t52);
self.ne = self.ne + 1;
}
3 | 4 => { // header_byte_code, font_dimen_code
c = self.cur_mod;
self.get_x_next();
self.scan_expression();
if (self.cur_type != KNOWN) || (self.cur_exp < 32768) {
self.disp_err(MEM_MIN, 1019);
self.help_ptr = 2;
self.help_line[1] = 1020;
self.help_line[0] = 1021;
self.put_get_error();
} else {
j = self.round_unscaled(self.cur_exp);
if self.cur_cmd != COLON {
self.missing_err(58);
self.help_ptr = 1;
self.help_line[0] = 1022;
self.back_error();
}
if c == HEADER_BYTE_CODE {
loop {
if j > HEADER_SIZE {
self.overflow(1007, HEADER_SIZE);
}
let t57 = self.get_code();
let t58 = (j - 1) as usize;
self.header_byte[t58] = t57;
j = j + 1;
if self.cur_cmd != COMMA { break; } }
} else {
loop {
if j > MAX_FONT_DIMEN {
self.overflow(1008, MAX_FONT_DIMEN);
}
while j > self.np {
self.np = self.np + 1;
let t59 = (self.np - 1) as usize;
self.param[t59] = 0;
}
self.get_x_next();
self.scan_expression();
if self.cur_type != KNOWN {
self.disp_err(MEM_MIN, 1040);
self.help_ptr = 1;
self.help_line[0] = 309;
self.put_get_flush_error(0);
}
let t61 = (j - 1) as usize;
let t62 = self.cur_exp;
self.param[t61] = t62;
j = j + 1;
if self.cur_cmd != COMMA { break; } }
}
}
}
_ => {
}
}
}

pub fn do_special(&mut self) {
let mut m: i32 = Default::default();
m = self.cur_mod;
self.get_x_next();
self.scan_expression();
if self.internal[(PROOFING - 1) as usize] >= 0 {
if self.cur_type != m {
self.disp_err(MEM_MIN, 1060);
self.help_ptr = 1;
self.help_line[0] = 1061;
self.put_get_error();
} else {
if self.output_file_name == 0 {
self.init_gf();
}
if m == STRING_TYPE {
self.gf_string(self.cur_exp, 0);
} else {
let t2 = self.gf_ptr as usize;
let t3 = (YYY) as u8;
self.gf_buf[t2] = t3;
self.gf_ptr = self.gf_ptr + 1;
if self.gf_ptr == self.gf_limit {
self.gf_swap();
}
self.gf_four(self.cur_exp);
}
}
}
self.flush_cur_exp(0);
}

pub fn main_control(&mut self) {
loop {
self.do_statement();
if self.cur_cmd == END_GROUP {
if self.interaction == ERROR_STOP_MODE {
}
self.print_nl(261);
self.print(910);
self.help_ptr = 2;
self.help_line[1] = 911;
self.help_line[0] = 689;
self.flush_error(0);
}
if self.cur_cmd == STOP { break; } }
}

pub fn sort_in(&mut self, mut v: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
p = 3000000 - 1;
'found_on1: {
loop {
q = self.mem[p as usize].rh();
if v <= self.mem[(q + 1) as usize].int() {
break 'found_on1;
}
p = q;
}
}
if v < self.mem[(q + 1) as usize].int() {
r = self.get_node(VALUE_NODE_SIZE);
self.mem[(r + 1) as usize].set_int(v);
self.mem[r as usize].set_rh(q);
self.mem[p as usize].set_rh(r);
}
result = self.mem[p as usize].rh();
result }

pub fn min_cover(&mut self, mut d: i32) -> i32 {
let mut result: i32 = Default::default();
let mut p: i32 = Default::default();
let mut l: i32 = Default::default();
let mut m: i32 = Default::default();
m = 0;
p = self.mem[(3000000 - 1) as usize].rh();
self.perturbation = 2147483647;
while p != (((((MEM_MIN + 3) + 10) + 2) + 2) + 2) {
m = m + 1;
l = self.mem[(p + 1) as usize].int();
loop {
p = self.mem[p as usize].rh();
if self.mem[(p + 1) as usize].int() > (l + d) { break; } }
if (self.mem[(p + 1) as usize].int() - l) < self.perturbation {
self.perturbation = self.mem[(p + 1) as usize].int() - l;
}
}
result = m;
result }

pub fn threshold(&mut self, mut m: i32) -> i32 {
let mut result: i32 = Default::default();
let mut d: i32 = Default::default();
self.excess = self.min_cover(0) - m;
if self.excess <= 0 {
result = 0;
} else {
loop {
d = self.perturbation;
if self.min_cover(d + d) <= m { break; } }
while self.min_cover(d) > m {
d = self.perturbation;
}
result = d;
}
result }

pub fn skimp(&mut self, mut m: i32) -> i32 {
let mut result: i32 = Default::default();
let mut d: i32 = Default::default();
let mut p: i32 = Default::default();
let mut q: i32 = Default::default();
let mut r: i32 = Default::default();
let mut l: i32 = Default::default();
let mut v: i32 = Default::default();
d = self.threshold(m);
self.perturbation = 0;
q = 3000000 - 1;
m = 0;
p = self.mem[(3000000 - 1) as usize].rh();
while p != (((((MEM_MIN + 3) + 10) + 2) + 2) + 2) {
m = m + 1;
l = self.mem[(p + 1) as usize].int();
self.mem[p as usize].set_lh(m);
if self.mem[(self.mem[p as usize].rh() + 1) as usize].int() <= (l + d) {
loop {
p = self.mem[p as usize].rh();
self.mem[p as usize].set_lh(m);
self.excess = self.excess - 1;
if self.excess == 0 {
d = 0;
}
if self.mem[(self.mem[p as usize].rh() + 1) as usize].int() > (l + d) { break; } }
v = l + ((self.mem[(p + 1) as usize].int() - l) / 2);
if (self.mem[(p + 1) as usize].int() - v) > self.perturbation {
self.perturbation = self.mem[(p + 1) as usize].int() - v;
}
r = q;
loop {
r = self.mem[r as usize].rh();
self.mem[(r + 1) as usize].set_int(v);
if r == p { break; } }
self.mem[q as usize].set_rh(p);
}
q = p;
p = self.mem[p as usize].rh();
}
result = m;
result }

pub fn tfm_warning(&mut self, mut m: i32) {
self.print_nl(1041);
self.print(self.int_name[(m - 1) as usize]);
self.print(1042);
self.print_scaled(self.perturbation);
self.print(1043);
}

pub fn fix_design_size(&mut self) {
let mut d: i32 = Default::default();
d = self.internal[(DESIGN_SIZE - 1) as usize];
if (d < 65536) || (d >= 134217728) {
if d != 0 {
self.print_nl(1044);
}
d = 8388608;
self.internal[(DESIGN_SIZE - 1) as usize] = d;
}
if self.header_byte[4] < 0 {
if self.header_byte[5] < 0 {
if self.header_byte[6] < 0 {
if self.header_byte[7] < 0 {
self.header_byte[4] = d / 1048576;
self.header_byte[5] = (d / 4096) % 256;
self.header_byte[6] = (d / 16) % 256;
self.header_byte[7] = (d % 16) * 16;
}
}
}
}
self.max_tfm_dimen = ((16 * self.internal[(DESIGN_SIZE - 1) as usize]) - 1) - (self.internal[(DESIGN_SIZE - 1) as usize] / 2097152);
if self.max_tfm_dimen >= 134217728 {
self.max_tfm_dimen = 134217728 - 1;
}
}

pub fn dimen_out(&mut self, mut x: i32) -> i32 {
let mut result: i32 = Default::default();
if x.abs() > self.max_tfm_dimen {
self.tfm_changed = self.tfm_changed + 1;
if x > 0 {
x = self.max_tfm_dimen;
} else {
x = -self.max_tfm_dimen;
}
}
x = self.make_scaled(x * 16, self.internal[(DESIGN_SIZE - 1) as usize]);
result = x;
result }

pub fn fix_check_sum(&mut self) {
let mut k: i32 = Default::default();
let mut b1: i32 = Default::default();
let mut b2: i32 = Default::default();
let mut b3: i32 = Default::default();
let mut b4: i32 = Default::default();
let mut x: i32 = Default::default();
'exit_on1: {
if self.header_byte[0] < 0 {
if self.header_byte[1] < 0 {
if self.header_byte[2] < 0 {
if self.header_byte[3] < 0 {
b1 = self.bc;
b2 = self.ec;
b3 = self.bc;
b4 = self.ec;
self.tfm_changed = 0;
for t2 in self.bc..=self.ec { k = t2;
if self.char_exists[k as usize] {
x = self.dimen_out(self.mem[(self.tfm_width[k as usize] + 1) as usize].int()) + ((k + 4) * 4194304);
b1 = ((b1 + b1) + x) % 255;
b2 = ((b2 + b2) + x) % 253;
b3 = ((b3 + b3) + x) % 251;
b4 = ((b4 + b4) + x) % 247;
}
}
self.header_byte[0] = b1;
self.header_byte[1] = b2;
self.header_byte[2] = b3;
self.header_byte[3] = b4;
break 'exit_on1;
}
}
}
}
for t7 in 1..=4 { k = t7;
if self.header_byte[(k - 1) as usize] < 0 {
self.header_byte[(k - 1) as usize] = 0;
}
}
}
}

pub fn tfm_two(&mut self, mut x: i32) {
self.write_byte(Stream::TfmFile, (x / 256) as u8);
self.write_byte(Stream::TfmFile, (x % 256) as u8);
}

pub fn tfm_four(&mut self, mut x: i32) {
if x >= 0 {
self.write_byte(Stream::TfmFile, (x / 16777216) as u8);
} else {
x = x + 1073741824;
x = x + 1073741824;
self.write_byte(Stream::TfmFile, ((x / 16777216) + 128) as u8);
}
x = x % 16777216;
self.write_byte(Stream::TfmFile, (x / 65536) as u8);
x = x % 65536;
self.write_byte(Stream::TfmFile, (x / 256) as u8);
self.write_byte(Stream::TfmFile, (x % 256) as u8);
}

pub fn tfm_qqqq(&mut self, mut x: Word) {
self.write_byte(Stream::TfmFile, (x.b0() - MIN_QUARTERWORD) as u8);
self.write_byte(Stream::TfmFile, (x.b1() - MIN_QUARTERWORD) as u8);
self.write_byte(Stream::TfmFile, (x.b2() - MIN_QUARTERWORD) as u8);
self.write_byte(Stream::TfmFile, (x.b3() - MIN_QUARTERWORD) as u8);
}

pub fn final_cleanup(&mut self) {
let mut c: i32 = Default::default();
c = self.cur_mod;
if self.job_name == 0 {
self.open_log_file();
}
while self.input_ptr > 0 {
if self.cur_input.index_field > MAX_IN_OPEN {
self.end_token_list();
} else {
self.end_file_reading();
}
}
while self.loop_ptr != MEM_MIN {
self.stop_iteration();
}
while self.open_parens > 0 {
self.print(1075);
self.open_parens = self.open_parens - 1;
}
while self.cond_ptr != MEM_MIN {
self.print_nl(1076);
self.print_cmd_mod(FI_OR_ELSE, self.cur_if);
if self.if_line != 0 {
self.print(1077);
self.print_int(self.if_line);
}
self.print(1078);
self.if_line = self.mem[(self.cond_ptr + 1) as usize].int();
self.cur_if = self.mem[self.cond_ptr as usize].b1();
self.loop_ptr = self.cond_ptr;
self.cond_ptr = self.mem[self.cond_ptr as usize].rh();
self.free_node(self.loop_ptr, IF_NODE_SIZE);
}
if self.history != SPOTLESS {
if (self.history == WARNING_ISSUED) || (self.interaction < ERROR_STOP_MODE) {
if self.selector == TERM_AND_LOG {
self.selector = TERM_ONLY;
self.print_nl(1079);
self.selector = TERM_AND_LOG;
}
}
}
'exit_on1: {
if c == 1 {
self.store_base_file();
break 'exit_on1;
self.print_nl(1080);
break 'exit_on1;
}
}
}

pub fn init_prim(&mut self) {
self.primitive(410, INTERNAL_QUANTITY, TRACING_TITLES);
self.primitive(411, INTERNAL_QUANTITY, TRACING_EQUATIONS);
self.primitive(412, INTERNAL_QUANTITY, TRACING_CAPSULES);
self.primitive(413, INTERNAL_QUANTITY, TRACING_CHOICES);
self.primitive(414, INTERNAL_QUANTITY, TRACING_SPECS);
self.primitive(415, INTERNAL_QUANTITY, TRACING_PENS);
self.primitive(416, INTERNAL_QUANTITY, TRACING_COMMANDS);
self.primitive(417, INTERNAL_QUANTITY, TRACING_RESTORES);
self.primitive(418, INTERNAL_QUANTITY, TRACING_MACROS);
self.primitive(419, INTERNAL_QUANTITY, TRACING_EDGES);
self.primitive(420, INTERNAL_QUANTITY, TRACING_OUTPUT);
self.primitive(421, INTERNAL_QUANTITY, TRACING_STATS);
self.primitive(422, INTERNAL_QUANTITY, TRACING_ONLINE);
self.primitive(423, INTERNAL_QUANTITY, YEAR);
self.primitive(424, INTERNAL_QUANTITY, MONTH);
self.primitive(425, INTERNAL_QUANTITY, DAY);
self.primitive(426, INTERNAL_QUANTITY, TIME);
self.primitive(427, INTERNAL_QUANTITY, CHAR_CODE);
self.primitive(428, INTERNAL_QUANTITY, CHAR_EXT);
self.primitive(429, INTERNAL_QUANTITY, CHAR_WD);
self.primitive(430, INTERNAL_QUANTITY, CHAR_HT);
self.primitive(431, INTERNAL_QUANTITY, CHAR_DP);
self.primitive(432, INTERNAL_QUANTITY, CHAR_IC);
self.primitive(433, INTERNAL_QUANTITY, CHAR_DX);
self.primitive(434, INTERNAL_QUANTITY, CHAR_DY);
self.primitive(435, INTERNAL_QUANTITY, DESIGN_SIZE);
self.primitive(436, INTERNAL_QUANTITY, HPPP);
self.primitive(437, INTERNAL_QUANTITY, VPPP);
self.primitive(438, INTERNAL_QUANTITY, X_OFFSET);
self.primitive(439, INTERNAL_QUANTITY, Y_OFFSET);
self.primitive(440, INTERNAL_QUANTITY, PAUSING);
self.primitive(441, INTERNAL_QUANTITY, SHOWSTOPPING);
self.primitive(442, INTERNAL_QUANTITY, FONTMAKING);
self.primitive(443, INTERNAL_QUANTITY, PROOFING);
self.primitive(444, INTERNAL_QUANTITY, SMOOTHING);
self.primitive(445, INTERNAL_QUANTITY, AUTOROUNDING);
self.primitive(446, INTERNAL_QUANTITY, GRANULARITY);
self.primitive(447, INTERNAL_QUANTITY, FILLIN);
self.primitive(448, INTERNAL_QUANTITY, TURNING_CHECK);
self.primitive(449, INTERNAL_QUANTITY, WARNING_CHECK);
self.primitive(450, INTERNAL_QUANTITY, BOUNDARY_CHAR);
self.primitive(409, PATH_JOIN, 0);
self.primitive(91, LEFT_BRACKET, 0);
let t1 = ((HASH_BASE + HASH_SIZE) + 3 - 1) as usize;
let t2 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t1] = t2;
self.primitive(93, RIGHT_BRACKET, 0);
self.primitive(125, RIGHT_BRACE, 0);
self.primitive(123, LEFT_BRACE, 0);
self.primitive(58, COLON, 0);
let t3 = ((HASH_BASE + HASH_SIZE) + 5 - 1) as usize;
let t4 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t3] = t4;
self.primitive(459, DOUBLE_COLON, 0);
self.primitive(460, BCHAR_LABEL, 0);
self.primitive(461, ASSIGNMENT, 0);
self.primitive(44, COMMA, 0);
self.primitive(59, SEMICOLON, 0);
let t5 = ((HASH_BASE + HASH_SIZE) + 6 - 1) as usize;
let t6 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t5] = t6;
self.primitive(92, RELAX, 0);
self.primitive(462, ADD_TO_COMMAND, 0);
self.primitive(463, AT_TOKEN, 0);
self.primitive(464, AT_LEAST, 0);
self.primitive(465, BEGIN_GROUP, 0);
self.bg_loc = self.cur_sym;
self.primitive(466, CONTROLS, 0);
self.primitive(467, CULL_COMMAND, 0);
self.primitive(468, CURL_COMMAND, 0);
self.primitive(469, DELIMITERS, 0);
self.primitive(470, DISPLAY_COMMAND, 0);
self.primitive(453, END_GROUP, 0);
let t7 = ((HASH_BASE + HASH_SIZE) + 10 - 1) as usize;
let t8 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t7] = t8;
self.eg_loc = self.cur_sym;
self.primitive(471, EVERY_JOB_COMMAND, 0);
self.primitive(472, EXIT_TEST, 0);
self.primitive(473, EXPAND_AFTER, 0);
self.primitive(474, FROM_TOKEN, 0);
self.primitive(475, IN_WINDOW, 0);
self.primitive(476, INTERIM_COMMAND, 0);
self.primitive(477, LET_COMMAND, 0);
self.primitive(478, NEW_INTERNAL, 0);
self.primitive(479, OF_TOKEN, 0);
self.primitive(480, OPEN_WINDOW, 0);
self.primitive(481, RANDOM_SEED, 0);
self.primitive(482, SAVE_COMMAND, 0);
self.primitive(483, SCAN_TOKENS, 0);
self.primitive(484, SHIP_OUT_COMMAND, 0);
self.primitive(485, SKIP_TO, 0);
self.primitive(486, STEP_TOKEN, 0);
self.primitive(487, STR_OP, 0);
self.primitive(488, TENSION, 0);
self.primitive(489, TO_TOKEN, 0);
self.primitive(490, UNTIL_TOKEN, 0);
self.primitive(654, MACRO_DEF, START_DEF);
self.primitive(655, MACRO_DEF, VAR_DEF);
self.primitive(656, MACRO_DEF, SECONDARY_PRIMARY_MACRO);
self.primitive(657, MACRO_DEF, TERTIARY_SECONDARY_MACRO);
self.primitive(658, MACRO_DEF, EXPRESSION_TERTIARY_MACRO);
self.primitive(454, MACRO_DEF, END_DEF);
let t9 = ((HASH_BASE + HASH_SIZE) + 8 - 1) as usize;
let t10 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t9] = t10;
self.primitive(659, ITERATION, ((HASH_BASE + HASH_SIZE) + 12) + 1);
self.primitive(660, ITERATION, (((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE);
self.primitive(661, ITERATION, START_FOREVER);
self.primitive(455, ITERATION, END_FOR);
let t11 = ((HASH_BASE + HASH_SIZE) + 7 - 1) as usize;
let t12 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t11] = t12;
self.primitive(662, MACRO_SPECIAL, QUOTE);
self.primitive(663, MACRO_SPECIAL, MACRO_PREFIX);
self.primitive(64, MACRO_SPECIAL, MACRO_AT);
self.primitive(664, MACRO_SPECIAL, MACRO_SUFFIX);
self.primitive(675, PARAM_TYPE, ((HASH_BASE + HASH_SIZE) + 12) + 1);
self.primitive(676, PARAM_TYPE, (((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE);
self.primitive(677, PARAM_TYPE, ((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE);
self.primitive(678, PARAM_TYPE, PRIMARY_MACRO);
self.primitive(679, PARAM_TYPE, SECONDARY_MACRO);
self.primitive(680, PARAM_TYPE, TERTIARY_MACRO);
self.primitive(690, INPUT, 0);
self.primitive(616, INPUT, 1);
self.primitive(717, IF_TEST, IF_CODE);
self.primitive(452, FI_OR_ELSE, FI_CODE);
let t13 = ((HASH_BASE + HASH_SIZE) + 9 - 1) as usize;
let t14 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t13] = t14;
self.primitive(718, FI_OR_ELSE, ELSE_CODE);
self.primitive(719, FI_OR_ELSE, ELSE_IF_CODE);
self.primitive(348, NULLARY, TRUE_CODE);
self.primitive(349, NULLARY, FALSE_CODE);
self.primitive(350, NULLARY, NULL_PICTURE_CODE);
self.primitive(351, NULLARY, NULL_PEN_CODE);
self.primitive(352, NULLARY, JOB_NAME_OP);
self.primitive(353, NULLARY, READ_STRING_OP);
self.primitive(354, NULLARY, PEN_CIRCLE);
self.primitive(355, NULLARY, NORMAL_DEVIATE);
self.primitive(356, UNARY, ODD_OP);
self.primitive(357, UNARY, KNOWN_OP);
self.primitive(358, UNARY, UNKNOWN_OP);
self.primitive(359, UNARY, NOT_OP);
self.primitive(360, UNARY, DECIMAL);
self.primitive(361, UNARY, REVERSE);
self.primitive(362, UNARY, MAKE_PATH_OP);
self.primitive(363, UNARY, MAKE_PEN_OP);
self.primitive(364, UNARY, TOTAL_WEIGHT_OP);
self.primitive(365, UNARY, OCT_OP);
self.primitive(366, UNARY, HEX_OP);
self.primitive(367, UNARY, ASCII_OP);
self.primitive(368, UNARY, CHAR_OP);
self.primitive(369, UNARY, LENGTH_OP);
self.primitive(370, UNARY, TURNING_OP);
self.primitive(371, UNARY, X_PART);
self.primitive(372, UNARY, Y_PART);
self.primitive(373, UNARY, XX_PART);
self.primitive(374, UNARY, XY_PART);
self.primitive(375, UNARY, YX_PART);
self.primitive(376, UNARY, YY_PART);
self.primitive(377, UNARY, SQRT_OP);
self.primitive(378, UNARY, M_EXP_OP);
self.primitive(379, UNARY, M_LOG_OP);
self.primitive(380, UNARY, SIN_D_OP);
self.primitive(381, UNARY, COS_D_OP);
self.primitive(382, UNARY, FLOOR_OP);
self.primitive(383, UNARY, UNIFORM_DEVIATE);
self.primitive(384, UNARY, CHAR_EXISTS_OP);
self.primitive(385, UNARY, ANGLE_OP);
self.primitive(386, CYCLE, CYCLE_OP);
self.primitive(43, PLUS_OR_MINUS, PLUS);
self.primitive(45, PLUS_OR_MINUS, MINUS);
self.primitive(42, SECONDARY_BINARY, TIMES);
self.primitive(47, SLASH, OVER);
let t15 = ((HASH_BASE + HASH_SIZE) + 4 - 1) as usize;
let t16 = self.eqtb[(self.cur_sym - 1) as usize];
self.eqtb[t15] = t16;
self.primitive(387, TERTIARY_BINARY, PYTHAG_ADD);
self.primitive(311, TERTIARY_BINARY, PYTHAG_SUB);
self.primitive(389, AND_COMMAND, AND_OP);
self.primitive(388, TERTIARY_BINARY, OR_OP);
self.primitive(60, EXPRESSION_BINARY, LESS_THAN);
self.primitive(390, EXPRESSION_BINARY, LESS_OR_EQUAL);
self.primitive(62, EXPRESSION_BINARY, GREATER_THAN);
self.primitive(391, EXPRESSION_BINARY, GREATER_OR_EQUAL);
self.primitive(61, EQUALS, EQUAL_TO);
self.primitive(392, EXPRESSION_BINARY, UNEQUAL_TO);
self.primitive(402, PRIMARY_BINARY, SUBSTRING_OF);
self.primitive(403, PRIMARY_BINARY, SUBPATH_OF);
self.primitive(404, PRIMARY_BINARY, DIRECTION_TIME_OF);
self.primitive(405, PRIMARY_BINARY, POINT_OF);
self.primitive(406, PRIMARY_BINARY, PRECONTROL_OF);
self.primitive(407, PRIMARY_BINARY, POSTCONTROL_OF);
self.primitive(408, PRIMARY_BINARY, PEN_OFFSET_OF);
self.primitive(38, AMPERSAND, CONCATENATE);
self.primitive(393, SECONDARY_BINARY, ROTATED_BY);
self.primitive(394, SECONDARY_BINARY, SLANTED_BY);
self.primitive(395, SECONDARY_BINARY, SCALED_BY);
self.primitive(396, SECONDARY_BINARY, SHIFTED_BY);
self.primitive(397, SECONDARY_BINARY, TRANSFORMED_BY);
self.primitive(398, SECONDARY_BINARY, X_SCALED);
self.primitive(399, SECONDARY_BINARY, Y_SCALED);
self.primitive(400, SECONDARY_BINARY, Z_SCALED);
self.primitive(401, TERTIARY_BINARY, INTERSECT);
self.primitive(341, TYPE_NAME, NUMERIC_TYPE);
self.primitive(327, TYPE_NAME, STRING_TYPE);
self.primitive(325, TYPE_NAME, BOOLEAN_TYPE);
self.primitive(332, TYPE_NAME, PATH_TYPE);
self.primitive(329, TYPE_NAME, PEN_TYPE);
self.primitive(334, TYPE_NAME, PICTURE_TYPE);
self.primitive(336, TYPE_NAME, TRANSFORM_TYPE);
self.primitive(337, TYPE_NAME, PAIR_TYPE);
self.primitive(912, STOP, 0);
self.primitive(913, STOP, 1);
self.primitive(273, MODE_COMMAND, BATCH_MODE);
self.primitive(274, MODE_COMMAND, NONSTOP_MODE);
self.primitive(275, MODE_COMMAND, SCROLL_MODE);
self.primitive(919, MODE_COMMAND, ERROR_STOP_MODE);
self.primitive(920, PROTECTION_COMMAND, 0);
self.primitive(921, PROTECTION_COMMAND, 1);
self.primitive(935, SHOW_COMMAND, SHOW_TOKEN_CODE);
self.primitive(936, SHOW_COMMAND, SHOW_STATS_CODE);
self.primitive(937, SHOW_COMMAND, SHOW_CODE);
self.primitive(938, SHOW_COMMAND, SHOW_VAR_CODE);
self.primitive(939, SHOW_COMMAND, SHOW_DEPENDENCIES_CODE);
self.primitive(956, THING_TO_ADD, CONTOUR_CODE);
self.primitive(957, THING_TO_ADD, DOUBLE_PATH_CODE);
self.primitive(958, THING_TO_ADD, ALSO_CODE);
self.primitive(959, WITH_OPTION, PEN_TYPE);
self.primitive(960, WITH_OPTION, KNOWN);
self.primitive(961, CULL_OP, DROP_CODE);
self.primitive(962, CULL_OP, KEEP_CODE);
self.primitive(992, MESSAGE_COMMAND, MESSAGE_CODE);
self.primitive(993, MESSAGE_COMMAND, ERR_MESSAGE_CODE);
self.primitive(994, MESSAGE_COMMAND, ERR_HELP_CODE);
self.primitive(1004, TFM_COMMAND, CHAR_LIST_CODE);
self.primitive(1005, TFM_COMMAND, LIG_TABLE_CODE);
self.primitive(1006, TFM_COMMAND, EXTENSIBLE_CODE);
self.primitive(1007, TFM_COMMAND, HEADER_BYTE_CODE);
self.primitive(1008, TFM_COMMAND, FONT_DIMEN_CODE);
self.primitive(1026, LIG_KERN_TOKEN, 0);
self.primitive(1027, LIG_KERN_TOKEN, 1);
self.primitive(1028, LIG_KERN_TOKEN, 5);
self.primitive(1029, LIG_KERN_TOKEN, 2);
self.primitive(1030, LIG_KERN_TOKEN, 6);
self.primitive(1031, LIG_KERN_TOKEN, 3);
self.primitive(1032, LIG_KERN_TOKEN, 7);
self.primitive(1033, LIG_KERN_TOKEN, 11);
self.primitive(1034, LIG_KERN_TOKEN, 128);
self.primitive(1058, SPECIAL_COMMAND, STRING_TYPE);
self.primitive(1059, SPECIAL_COMMAND, KNOWN);
}

pub fn init_tab(&mut self) {
let mut k: i32 = Default::default();
self.rover = (((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) + 1) + 1;
let t1 = self.rover as usize;
self.mem[t1].set_rh(268435455);
let t2 = self.rover as usize;
self.mem[t2].set_lh(1000);
let t3 = (self.rover + 1) as usize;
let t4 = self.rover;
self.mem[t3].set_lh(t4);
let t5 = (self.rover + 1) as usize;
let t6 = self.rover;
self.mem[t5].set_rh(t6);
self.lo_mem_max = self.rover + 1000;
let t7 = self.lo_mem_max as usize;
self.mem[t7].set_rh(MEM_MIN);
let t8 = self.lo_mem_max as usize;
self.mem[t8].set_lh(MEM_MIN);
for t9 in 3000000 - 2..=3000000 { k = t9;
let t10 = k as usize;
let t11 = self.mem[self.lo_mem_max as usize];
self.mem[t10] = t11;
}
self.avail = MEM_MIN;
self.mem_end = 3000000;
self.hi_mem_min = 3000000 - 2;
self.var_used = ((((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) + 1) + 1) - MEM_MIN;
self.dyn_used = (3000000 + 1) - self.hi_mem_min;
self.int_name[(TRACING_TITLES - 1) as usize] = 410;
self.int_name[(TRACING_EQUATIONS - 1) as usize] = 411;
self.int_name[(TRACING_CAPSULES - 1) as usize] = 412;
self.int_name[(TRACING_CHOICES - 1) as usize] = 413;
self.int_name[(TRACING_SPECS - 1) as usize] = 414;
self.int_name[(TRACING_PENS - 1) as usize] = 415;
self.int_name[(TRACING_COMMANDS - 1) as usize] = 416;
self.int_name[(TRACING_RESTORES - 1) as usize] = 417;
self.int_name[(TRACING_MACROS - 1) as usize] = 418;
self.int_name[(TRACING_EDGES - 1) as usize] = 419;
self.int_name[(TRACING_OUTPUT - 1) as usize] = 420;
self.int_name[(TRACING_STATS - 1) as usize] = 421;
self.int_name[(TRACING_ONLINE - 1) as usize] = 422;
self.int_name[(YEAR - 1) as usize] = 423;
self.int_name[(MONTH - 1) as usize] = 424;
self.int_name[(DAY - 1) as usize] = 425;
self.int_name[(TIME - 1) as usize] = 426;
self.int_name[(CHAR_CODE - 1) as usize] = 427;
self.int_name[(CHAR_EXT - 1) as usize] = 428;
self.int_name[(CHAR_WD - 1) as usize] = 429;
self.int_name[(CHAR_HT - 1) as usize] = 430;
self.int_name[(CHAR_DP - 1) as usize] = 431;
self.int_name[(CHAR_IC - 1) as usize] = 432;
self.int_name[(CHAR_DX - 1) as usize] = 433;
self.int_name[(CHAR_DY - 1) as usize] = 434;
self.int_name[(DESIGN_SIZE - 1) as usize] = 435;
self.int_name[(HPPP - 1) as usize] = 436;
self.int_name[(VPPP - 1) as usize] = 437;
self.int_name[(X_OFFSET - 1) as usize] = 438;
self.int_name[(Y_OFFSET - 1) as usize] = 439;
self.int_name[(PAUSING - 1) as usize] = 440;
self.int_name[(SHOWSTOPPING - 1) as usize] = 441;
self.int_name[(FONTMAKING - 1) as usize] = 442;
self.int_name[(PROOFING - 1) as usize] = 443;
self.int_name[(SMOOTHING - 1) as usize] = 444;
self.int_name[(AUTOROUNDING - 1) as usize] = 445;
self.int_name[(GRANULARITY - 1) as usize] = 446;
self.int_name[(FILLIN - 1) as usize] = 447;
self.int_name[(TURNING_CHECK - 1) as usize] = 448;
self.int_name[(WARNING_CHECK - 1) as usize] = 449;
self.int_name[(BOUNDARY_CHAR - 1) as usize] = 450;
self.hash_used = HASH_BASE + HASH_SIZE;
self.st_count = 0;
self.hash[((HASH_BASE + HASH_SIZE) + 11 - 1) as usize].set_rh(451);
self.hash[((HASH_BASE + HASH_SIZE) + 9 - 1) as usize].set_rh(452);
self.hash[((HASH_BASE + HASH_SIZE) + 10 - 1) as usize].set_rh(453);
self.hash[((HASH_BASE + HASH_SIZE) + 8 - 1) as usize].set_rh(454);
self.hash[((HASH_BASE + HASH_SIZE) + 7 - 1) as usize].set_rh(455);
self.hash[((HASH_BASE + HASH_SIZE) + 6 - 1) as usize].set_rh(59);
self.hash[((HASH_BASE + HASH_SIZE) + 5 - 1) as usize].set_rh(58);
self.hash[((HASH_BASE + HASH_SIZE) + 4 - 1) as usize].set_rh(47);
self.hash[((HASH_BASE + HASH_SIZE) + 3 - 1) as usize].set_rh(91);
self.hash[((HASH_BASE + HASH_SIZE) + 2 - 1) as usize].set_rh(41);
self.hash[(HASH_BASE + HASH_SIZE - 1) as usize].set_rh(456);
self.eqtb[((HASH_BASE + HASH_SIZE) + 2 - 1) as usize].set_lh(RIGHT_DELIMITER);
self.mem[(((((MEM_MIN + 3) + 10) + 2) + 2) + 2) as usize].set_lh(((HASH_BASE + HASH_SIZE) + 12) + 1);
self.mem[(((((MEM_MIN + 3) + 10) + 2) + 2) + 2) as usize].set_rh(MEM_MIN);
self.mem[3000000].set_lh(268435455);
self.mem[(MEM_MIN + 3) as usize].set_lh(MEM_MIN);
self.mem[(MEM_MIN + 3) as usize].set_rh(MEM_MIN);
self.mem[((MEM_MIN + 3) + 1) as usize].set_lh(1);
self.mem[((MEM_MIN + 3) + 1) as usize].set_rh(MEM_MIN);
for t72 in (MEM_MIN + 3) + 2..=(MEM_MIN + 3) + 8 { k = t72;
let t73 = k as usize;
let t74 = self.mem[((MEM_MIN + 3) + 1) as usize];
self.mem[t73] = t74;
}
self.mem[((MEM_MIN + 3) + 9) as usize].set_int(0);
self.mem[MEM_MIN as usize].set_rh(MEM_MIN);
self.mem[MEM_MIN as usize].set_lh(MEM_MIN);
self.mem[(MEM_MIN + 1) as usize].set_int(0);
self.mem[(MEM_MIN + 2) as usize].set_int(0);
self.serial_no = 0;
self.mem[((MEM_MIN + 3) + 10) as usize].set_rh((MEM_MIN + 3) + 10);
self.mem[(((MEM_MIN + 3) + 10) + 1) as usize].set_lh((MEM_MIN + 3) + 10);
self.mem[((MEM_MIN + 3) + 10) as usize].set_lh(MEM_MIN);
self.mem[(((MEM_MIN + 3) + 10) + 1) as usize].set_rh(MEM_MIN);
self.mem[((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) as usize].set_b1(ROOT);
self.mem[((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2) as usize].set_rh((HASH_BASE + HASH_SIZE) + 11);
self.eqtb[((HASH_BASE + HASH_SIZE) + 11 - 1) as usize].set_rh((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 2);
self.eqtb[((HASH_BASE + HASH_SIZE) + 11 - 1) as usize].set_lh(TAG_TOKEN);
self.eqtb[((HASH_BASE + HASH_SIZE) + 1 - 1) as usize].set_lh(REPEAT_LOOP + OUTER_TAG);
self.hash[((HASH_BASE + HASH_SIZE) + 1 - 1) as usize].set_rh(734);
self.mem[((((MEM_MIN + 3) + 10) + 2) + 2) as usize].set_b1(CAPSULE);
self.mem[((((((MEM_MIN + 3) + 10) + 2) + 2) + 2) + 1) as usize].set_int(1073741824);
self.mem[((((MEM_MIN + 3) + 10) + 2) + 1) as usize].set_int(0);
self.mem[(((MEM_MIN + 3) + 10) + 2) as usize].set_lh(0);
self.base_ident = 1067;
}

pub fn run(&mut self) {
self.history = FATAL_ERROR_STOP;
'final_end_on1: {
'start_of_mf_on1: {
if self.ready_already == 314159 {
break 'start_of_mf_on1;
}
self.bad = 0;
if (HALF_ERROR_LINE < 30) || (HALF_ERROR_LINE > (ERROR_LINE - 15)) {
self.bad = 1;
}
if MAX_PRINT_LINE < 60 {
self.bad = 2;
}
if (GF_BUF_SIZE % 8) != 0 {
self.bad = 3;
}
if (MEM_MIN + 1100) > 3000000 {
self.bad = 4;
}
if HASH_PRIME > HASH_SIZE {
self.bad = 5;
}
if (HEADER_SIZE % 4) != 0 {
self.bad = 6;
}
if (LIG_TABLE_SIZE < 255) || (LIG_TABLE_SIZE > 32510) {
self.bad = 7;
}
if MEM_MAX != 3000000 {
self.bad = 10;
}
if MEM_MAX < 3000000 {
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
if (MEM_MIN < 0) || (MEM_MAX >= 268435455) {
self.bad = 14;
}
if MAX_STRINGS > 268435455 {
self.bad = 15;
}
if BUF_SIZE > 268435455 {
self.bad = 16;
}
if ((MAX_QUARTERWORD - MIN_QUARTERWORD) < 255) || ((268435455 - 0) < 65535) {
self.bad = 17;
}
if (((HASH_BASE + HASH_SIZE) + 12) + MAX_INTERNAL) > 268435455 {
self.bad = 21;
}
if ((((((HASH_BASE + HASH_SIZE) + 12) + 1) + PARAM_SIZE) + PARAM_SIZE) + PARAM_SIZE) > 268435455 {
self.bad = 22;
}
if (15 * MOVE_INCREMENT) > BISTACK_SIZE {
self.bad = 31;
}
if (INT_PACKETS + (17 * INT_INCREMENT)) > BISTACK_SIZE {
self.bad = 32;
}
if BASE_DEFAULT_LENGTH > FILE_NAME_SIZE {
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
self.init_tab();
self.init_prim();
self.init_str_ptr = self.str_ptr;
self.init_pool_ptr = self.pool_ptr;
self.max_str_ptr = self.str_ptr;
self.max_pool_ptr = self.pool_ptr;
self.fix_date_and_time();
self.ready_already = 314159;
}
self.selector = TERM_ONLY;
self.tally = 0;
self.term_offset = 0;
self.file_offset = 0;
self.write_text(Stream::TermOut, "This is METAFONT, Version 2.71828182");
if self.base_ident == 0 {
self.write_text(Stream::TermOut, " (no base preloaded)");
self.write_byte(Stream::TermOut, b'\n');
} else {
self.slow_print(self.base_ident);
self.print_ln();
}
self.flush_terminal();
self.job_name = 0;
self.log_opened = false;
self.output_file_name = 0;
self.input_ptr = 0;
self.max_in_stack = 0;
self.in_open = 0;
self.open_parens = 0;
self.max_buf_stack = 0;
self.param_ptr = 0;
self.max_param_stack = 0;
self.first = 1;
self.cur_input.start_field = 1;
self.cur_input.index_field = 0;
self.line = 0;
self.cur_input.name_field = 0;
self.force_eof = false;
if !self.init_terminal() {
break 'final_end_on1;
}
self.cur_input.limit_field = self.last;
self.first = self.last + 1;
self.scanner_status = NORMAL;
if (self.base_ident == 0) || (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 38) {
if self.base_ident != 0 {
self.initialize();
}
if !self.open_base_file() {
break 'final_end_on1;
}
if !self.load_base_file() {
self.w_close(Stream::BaseFile);
break 'final_end_on1;
}
self.w_close(Stream::BaseFile);
while (self.cur_input.loc_field < self.cur_input.limit_field) && (i32::from(self.buffer[self.cur_input.loc_field as usize]) == 32) {
self.cur_input.loc_field = self.cur_input.loc_field + 1;
}
}
let t2 = self.cur_input.limit_field as usize;
let t3 = (37) as u8;
self.buffer[t2] = t3;
self.fix_date_and_time();
self.init_randoms(self.sys_time + (self.sys_day * 65536));
if self.interaction == BATCH_MODE {
self.selector = NO_PRINT;
} else {
self.selector = TERM_ONLY;
}
if self.cur_input.loc_field < self.cur_input.limit_field {
if i32::from(self.buffer[self.cur_input.loc_field as usize]) != 92 {
self.start_input();
}
}
self.history = SPOTLESS;
if self.start_sym > 0 {
self.cur_sym = self.start_sym;
self.back_input();
}
self.main_control();
self.final_cleanup();
self.close_files_and_terminate();
}
self.ready_already = 0;
}
}

/// The strings that Tangle would have put in the pool file, from number 256.
pub const POOL: &[&str] = &[
"buffer size",
"pool size",
"number of strings",
"???",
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
"",
"Emergency stop",
"METAFONT capacity exceeded, sorry [",
"If you really absolutely need more capacity,",
"you can ask a wizard to enlarge me.",
"This can't happen (",
"I'm broken. Please show this to someone who can fix can fix",
"I can't go on meeting you like this",
"One of your faux pas seems to have wounded me deeply...",
"in fact, I'm barely conscious. Please fix it and try again.",
"Interruption",
"You rang?",
"Try to insert an instruction for me (e.g., `I show x;'),",
"unless you just want to quit by typing `X'.",
"Missing `",
"' has been inserted",
"Arithmetic overflow",
"Uh, oh. A little while ago one of the quantities that I was",
"computing got too large, so I'm afraid your answers will be",
"somewhat askew. You'll probably have to adopt different",
"tactics next time. But I shall try to carry on anyway.",
"Square root of ",
" has been replaced by 0",
"Since I don't take square roots of negative numbers,",
"I'm zeroing this one. Proceed, with fingers crossed.",
"Pythagorean subtraction ",
"+-+",
"Logarithm of ",
"Since I don't take logs of non-positive numbers,",
"angle(0,0) is taken as zero",
"The `angle' between two identical points is undefined.",
"main memory size",
"AVAIL list clobbered at ",
"Double-AVAIL list clobbered at ",
"Doubly free location at ",
"Bad flag at ",
"New busy locs:",
"LINK(",
"INFO(",
"vacuous",
"boolean",
"unknown boolean",
"string",
"unknown string",
"pen",
"unknown pen",
"future pen",
"path",
"unknown path",
"picture",
"unknown picture",
"transform",
"pair",
"known numeric",
"dependent",
"proto-dependent",
"numeric",
"independent",
"token list",
"structured",
"unsuffixed macro",
"suffixed macro",
"undefined",
"true",
"false",
"nullpicture",
"nullpen",
"jobname",
"readstring",
"pencircle",
"normaldeviate",
"odd",
"known",
"unknown",
"not",
"decimal",
"reverse",
"makepath",
"makepen",
"totalweight",
"oct",
"hex",
"ASCII",
"char",
"length",
"turningnumber",
"xpart",
"ypart",
"xxpart",
"xypart",
"yxpart",
"yypart",
"sqrt",
"mexp",
"mlog",
"sind",
"cosd",
"floor",
"uniformdeviate",
"charexists",
"angle",
"cycle",
"++",
"or",
"and",
"<=",
">=",
"<>",
"rotated",
"slanted",
"scaled",
"shifted",
"transformed",
"xscaled",
"yscaled",
"zscaled",
"intersectiontimes",
"substring",
"subpath",
"directiontime",
"point",
"precontrol",
"postcontrol",
"penoffset",
"..",
"tracingtitles",
"tracingequations",
"tracingcapsules",
"tracingchoices",
"tracingspecs",
"tracingpens",
"tracingcommands",
"tracingrestores",
"tracingmacros",
"tracingedges",
"tracingoutput",
"tracingstats",
"tracingonline",
"year",
"month",
"day",
"time",
"charcode",
"charext",
"charwd",
"charht",
"chardp",
"charic",
"chardx",
"chardy",
"designsize",
"hppp",
"vppp",
"xoffset",
"yoffset",
"pausing",
"showstopping",
"fontmaking",
"proofing",
"smoothing",
"autorounding",
"granularity",
"fillin",
"turningcheck",
"warningcheck",
"boundarychar",
"a bad variable",
"fi",
"endgroup",
"enddef",
"endfor",
" INACCESSIBLE",
"hash size",
"EQUIV(",
"::",
"||:",
":=",
"addto",
"at",
"atleast",
"begingroup",
"controls",
"cull",
"curl",
"delimiters",
"display",
"everyjob",
"exitif",
"expandafter",
"from",
"inwindow",
"interim",
"let",
"newinternal",
"of",
"openwindow",
"randomseed",
"save",
"scantokens",
"shipout",
"skipto",
"step",
"str",
"tension",
"to",
"until",
"token",
" ETC.",
" CLOBBERED",
" IMPOSSIBLE",
" NONEXISTENT",
" BAD",
"[]",
"(EXPR",
"(SUFFIX",
"(TEXT",
"->",
">->",
"<expr>->",
"<expr>of<primary>->",
"<suffix>->",
"<text>->",
"(SAVED)",
"var",
"xx",
"xy",
"yx",
"yy",
"%CAPSULE",
"part ",
"struct",
"{restoring ",
"Path",
"{open?}",
"..control?",
" ..",
"{curl ",
"..tension ",
" and ",
"..controls ",
"??",
", before choices",
", after choices",
"Some number got too big",
"The path that I just computed is out of range.",
"So it will probably look funny. Proceed, for a laugh.",
"path size",
"Edge structure",
"row ",
" |",
"Scaled picture would be too big",
"I can't yscale the picture as requested---it would",
"make some coordinates too large or too small.",
"Proceed, and I'll omit the transformation.",
"I can't xscale the picture as requested---it would",
"move table size",
"Tracing edges",
" (weight ",
"(No new edges added.)",
"Cycle spec",
" % beginning in octant `",
"% entering octant `",
" & cycle",
"ENE",
"NNE",
"NNW",
"WNW",
"WSW",
"SSW",
"SSE",
"ESE",
"   ..controls ",
" % segment ",
" (",
", before subdivision into octants",
", after subdivision",
", after subdivision and double autorounding",
", after subdivision and autorounding",
"Curve out of range",
"At least one of the coordinates in the path I'm about to",
"digitize was really huge (potentially bigger than 4095).",
"So I've cut it back to the maximum size.",
"The results will probably be pretty wild.",
"rounding table size",
"Pen polygon",
" .. cycle",
" .. ",
" (newly created)",
"Pen too large",
"The cycle you specified has a coordinate of 4095.5 or more.",
"So I've replaced it by the trivial path `(0,0)..cycle'.",
"Pen cycle must be convex",
"The cycle you specified either has consecutive equal points",
"or turns right or turns through more than 360 degrees.",
"pen polygon size",
"@ Octant ",
" offset",
"), from ",
" to ",
"@ retrograde line from ",
"@ transition line ",
", from ",
"independent variables",
"dep",
"*4",
"Value is too large (",
"The equation I just processed has given some variable",
"a value of 4096 or more. Continue and I'll try to cope",
"with that big value; but it might be dangerous.",
"(Set warningcheck:=0 to suppress this message.)",
"#### ",
"## ",
"Bad PREVDEP at ",
"Out of order at ",
"Redundant equation",
"I already knew that this equation was true.",
"But perhaps no harm has been done; let's continue.",
"[unknown command code!]",
"<*>",
"<insert>",
"<scantokens>",
"l.",
"<forever> ",
"<argument> ",
"<recently read> ",
"<to be read again> ",
"<inserted text> ",
"<for(",
")> ",
"input stack size",
"text input levels",
"endinput",
"Incomplete if; all text was ignored after line ",
"A forbidden `outer' token occurred in skipped text.",
"This kind of error happens when you say `if...' and forget",
"the matching `fi'. I've inserted a `fi'; this might work.",
"The file ended while I was skipping conditional text.",
"File ended",
"Forbidden token found",
" while scanning ",
"I suspect you have forgotten an `enddef',",
"causing me to read past where you wanted me to stop.",
"I'll try to recover; but if the error is serious,",
"you'd better type `E' or `X' now and fix your file.",
"to the end of the statement",
"A previous error seems to have propagated,",
"a text argument",
"It seems that a right delimiter was left out,",
"the definition of ",
"the text of a ",
" loop",
"I suspect you have forgotten an `endfor',",
"Runaway ",
"text?",
"definition?",
"loop?",
"Text line contains an invalid character",
"A funny symbol that I can't read has just been input.",
"Continue, and I'll forget that it ever happened.",
"Incomplete string token has been flushed",
"Strings should finish on the same line as they began.",
"I've deleted the partial string; you might want to",
"insert another by typing, e.g., `I\"new string\"'.",
"Enormous number has been reduced",
"I can't handle numbers bigger than about 4095.99998;",
"so I've changed your constant to that maximum amount.",
"(Please type a command or say `end')",
"*** (job aborted, no legal end found)",
"=>",
"def",
"vardef",
"primarydef",
"secondarydef",
"tertiarydef",
"for",
"forsuffixes",
"forever",
"quote",
"#@",
"@#",
"Missing symbolic token inserted",
"Sorry: You can't redefine a number, string, or expr.",
"I've inserted an inaccessible symbol so that your",
"definition will be completed without mixing me up too badly.",
"Sorry: You can't redefine my error-recovery tokens.",
"The next thing in this `def' should have been `=',",
"because I've already looked at the definition heading.",
"But don't worry; I'll pretend that an equals sign",
"was present. Everything from here to `enddef'",
"will be the replacement text of this macro.",
"expr",
"suffix",
"text",
"primary",
"secondary",
"tertiary",
"This variable already starts with a macro",
"After `vardef a' you can't say `vardef a.b'.",
"So I'll have to discard this definition.",
"Missing parameter type; `expr' will be assumed",
"You should've had `expr' or `suffix' or `text' here.",
"parameter stack size",
"Extra `endfor'",
"I'm not currently working on a for loop,",
"so I had better not try to end anything.",
"input",
"Lost loop",
"I'm confused; after exiting from a loop, I still seem",
"to want to repeat it. I'll try to forget the problem.",
"No loop is in progress",
"Why say `exitif' when there's nothing to exit from?",
"After `exitif <boolean expr>' I expect to see a semicolon.",
"I shall pretend that one was there.",
"*** (loop confusion)",
"Not a string",
"I'm going to flush this expression, since",
"scantokens should be followed by a known string.",
")<-",
"Too many arguments to ",
"  Missing `",
"I'm going to assume that the comma I just read was a",
"right delimiter, and then I'll begin expanding the macro.",
"You might want to delete some tokens before continuing.",
"Missing argument to ",
"That macro has more parameters than you thought.",
"I'll continue by pretending that each missing argument",
"is either zero or null.",
"I've finished reading a macro argument and am about to",
"read another; the arguments weren't delimited correctly.",
"I've gotten to the end of the macro parameter list.",
" for ",
"I've got the first argument; will look now for the other.",
"if",
"else",
"elseif",
"There should've been a colon after the condition.",
"{true}",
"{false}",
"Extra ",
"I'm ignoring this; it doesn't match any if.",
"Improper ",
"When you say `for x=a step b until c',",
"the initial value `a' and the step size `b'",
"and the final value `c' must have known numeric values.",
"The next thing in this loop should have been `=' or `:='.",
"was present, and I'll look for the values next.",
"The next thing in this loop should have been a `:'.",
"So I'll pretend that a colon was present;",
"everything from here to `endfor' will be iterated.",
" ENDFOR",
"{loop value=",
"initial value",
"step size",
"I assume you meant to say `until' after `step'.",
"So I'll look for the final value and colon next.",
"final value",
"MFinputs:",
".base",
"input file name",
"I can't find file `",
"I can't write on file `",
"'.",
".mf",
"Please type another ",
"*** (job aborted, file error in nonstop mode)",
": ",
"mfput",
".log",
"**",
"transcript file name",
"  ",
"file name for output",
"File names can't appear within macros",
"Sorry...I've converted what follows to tokens,",
"possibly garbaging the name you gave.",
"Please delete the tokens and insert the name again.",
"exp",
" (see the transcript file)",
" (future pen)",
"linearform",
">> ",
"recycle",
"### ",
" = ",
"A primary",
" expression can't begin with `",
"I'm afraid I need some sort of value in order to continue,",
"so I've tentatively inserted `0'. You may want to",
"delete this zero and insert something else;",
"see Chapter 27 of The METAFONTbook for an example.",
"Nonnumeric ypart has been replaced by 0",
"I thought you were giving me a pair `(x,y)'; but",
"after finding a nice xpart `x' I found a ypart `y'",
"that isn't of numeric type. So I've changed y to zero.",
"(The y that I didn't like appears above the error message.)",
"A group begun on line ",
" never ended",
"I saw a `begingroup' back there that hasn't been matched",
"by `endgroup'. So I've inserted `endgroup' now.",
"Division by zero",
"I'll pretend that you meant to divide by 1.",
"Improper subscript has been replaced by zero",
"A bracketed subscript must have a known numeric value;",
"unfortunately, what I found was the value that appears just",
"above this error message. So I'll try a zero subscript.",
"Variable ",
" has been obliterated",
"It seems you did a nasty thing---probably by accident,",
"but nevertheless you nearly hornswoggled me...",
"While I was evaluating the right-hand side of this",
"command, something happened, and the left-hand side",
"is no longer a variable! So I won't change anything.",
"While I was evaluating the suffix of this variable,",
"something was redefined, and it's no longer a variable!",
"In order to get back on my feet, I've inserted `0' instead.",
"copy",
"I've scanned an expression of the form `a[b,c',",
"so a right bracket should have come next.",
"I've seen a `[' and a subscript value, in a suffix,",
"A secondary",
"A tertiary",
"Pen path must be a cycle",
"I can't make a pen from the given path.",
"An",
"Undefined coordinates have been replaced by (0,0)",
"I need x and y numbers for this part of the path.",
"The value I found (see above) was no good;",
"so I'll try to keep going by using zero instead.",
"(Chapter 27 of The METAFONTbook explains that",
"you might want to type `I ???' now.)",
"Undefined x coordinate has been replaced by 0",
"I need a `known' x value for this part of the path.",
"Undefined y coordinate has been replaced by 0",
"I need a `known' y value for this part of the path.",
"I've scanned a direction spec for part of a path,",
"so a right brace should have come next.",
"Improper curl has been replaced by 1",
"A curl must be a known, nonnegative number.",
"I've got the x coordinate of a path direction;",
"will look for the y coordinate next.",
"A path join command should end with two dots.",
"Improper tension has been set to 1",
"The expression above should have been a number >=3/4.",
"Paths don't touch; `&' will be changed to `..'",
"When you join paths `p&q', the ending point of p",
"must be exactly equal to the starting point of q.",
"So I'm going to pretend that you said `p..q' instead.",
"Undefined condition will be treated as `false'",
"The expression shown above should have had a definite",
"true-or-false value. I'm changing it to `false'.",
"*** (cannot readstring in nonstop modes)",
"unknown pair",
"unknown numeric",
"Not implemented: ",
"I'm afraid I don't know how to apply that operation to that",
"particular type. Continue, and I'll simply return the",
"argument (shown above) as the result of the operation.",
")}",
"String contains illegal digits",
"I zeroed out characters that weren't in the range 0..7.",
"I zeroed out characters that weren't hex digits.",
"Number too large (",
"I have trouble with numbers greater than 4095; watch out.",
"combination of types. Continue, and I'll return the second",
"argument (see above) as the result of the operation.",
"{(",
"The quantities shown above have not been equated.",
"Oh dear. I can't decide if the expression above is positive,",
"negative, or zero. So this comparison test won't be `true'.",
"Unknown relation will be considered false",
")*(",
"You're trying to divide the quantity shown above the error",
"message by zero. I'm going to divide it by one instead.",
"Improper transformation argument",
"The expression shown above has the wrong type,",
"so I can't transform anything using it.",
"Transform components aren't all known",
"I'm unable to apply a partially specified transformation",
"except to a fully known pair or transform.",
"That transformation is too hard",
"I can apply complicated transformations to paths,",
"but I can only do integer operations on pictures.",
"Too far to shift",
"I can't shift the picture as requested---it would",
"A statement can't begin with `",
"I was looking for the beginning of a new statement.",
"If you just proceed without changing anything, I'll ignore",
"everything up to the next `;'. Please insert a semicolon",
"now in front of anything that you don't want me to delete.",
"(See Chapter 27 of The METAFONTbook for an example.)",
"Extra tokens will be flushed",
"I've just read as much of that statement as I could fathom,",
"so a semicolon should have been next. It's very puzzling...",
"but I'll try to get myself back together, by ignoring",
"Isolated expression",
"I couldn't find an `=' or `:=' after the",
"expression that is shown above this error message,",
"so I guess I'll just ignore it and carry on.",
"Improper `:=' will be changed to `='",
"I didn't find a variable name at the left of the `:=',",
"so I'm going to pretend that you said `=' instead.",
")=(",
"Internal quantity `",
"' must receive a known value",
"I can't set an internal quantity to anything but a known",
"numeric value, so I'll have to ignore this assignment.",
"Equation cannot be performed (",
"I'm sorry, but I don't know how to make such things equal.",
"(See the two expressions just above the error message.)",
"Redundant or inconsistent equation",
"An equation between already-known quantities can't help.",
"But don't worry; continue and I'll just ignore it.",
"Inconsistent equation",
"The equation I just read contradicts what was said before.",
" (off by ",
"Declared variable conflicts with previous vardef",
"You can't use, e.g., `numeric foo[]' after `vardef foo'.",
"Proceed, and I'll ignore the illegal redeclaration.",
"Illegal suffix of declared variable will be flushed",
"Variables in declarations must consist entirely of",
"names and collective subscripts, e.g., `x[]a'.",
"Are you trying to use a reserved word in a variable name?",
"I'm going to discard the junk I found here,",
"up to the next comma or the end of the declaration.",
"Explicit subscripts like `x15a' aren't permitted.",
"Extra `endgroup'",
"I'm not currently working on a `begingroup',",
"end",
"dump",
"Always say `randomseed:=<numeric expression>'.",
"Unknown value will be ignored",
"Your expression was too random for me to handle,",
"so I won't change the random seed just now.",
"{randomseed:=",
"errorstopmode",
"inner",
"outer",
"I found no right delimiter to match a left one. So I've",
"put one in, behind the scenes; this may fix the problem.",
"The token `",
"' is no longer a right delimiter",
"Strange: This token has lost its former meaning!",
"I'll read it as a right delimiter this time;",
"but watch out, I'll probably miss it later.",
"(%CAPSULE)",
"' isn't an internal quantity",
"Something like `tracingonline' should follow `interim'.",
"You should have said `let symbol = something'.",
"was present. The next token I read will be `something'.",
"number of internals",
"showtoken",
"showstats",
"show",
"showvariable",
"showdependencies",
"> ",
"(outer) ",
"lef",
"righ",
"t delimiter that matches ",
"tag",
"variable",
"macro:",
"'d macro:",
"[repeat the loop]",
"Memory usage ",
" still untouched)",
"String usage ",
"=macro:",
"OK",
"This isn't an error message; I'm just showing something.",
"contour",
"doublepath",
"also",
"withpen",
"withweight",
"dropping",
"keeping",
"Improper type",
"Next time say `withweight <known numeric expression>';",
"I'll ignore the bad `with' clause and look for another.",
"Next time say `withpen <known pen expression>';",
"Weight must be -3, -2, -1, +1, +2, or +3",
" is the wrong type (",
"I was looking for a \"known\" picture variable.",
"So I'll not change anything just now.",
"Not a suitable variable",
"At this point I needed to see the name of a picture variable.",
"(Or perhaps you have indeed presented me with one; I might",
"have missed it, if it wasn't followed by the proper token.)",
"Improper `addto'",
"This expression should have specified a known picture.",
"This expression should have been a known path.",
"Not a cycle",
"That contour should have ended with `..cycle' or `&cycle'.",
"Strange path (turning number is zero)",
"Backwards path (turning number is negative)",
"The path doesn't have a counterclockwise orientation,",
"so I'll probably have trouble drawing it.",
"(See Chapter 27 of The METAFONTbook for more help.)",
"Bad window number",
"It should be the number of an open window.",
"Improper `openwindow'",
"Say `openwindow k from (r0,c0) to (r1,c1) at (x,y)',",
"where all quantities are known and k is between 0 and 15.",
"Bad culling amounts",
"Always cull by known amounts that exclude 0.",
"message",
"errmessage",
"errhelp",
"A message should be a known string expression.",
"(That was another `errmessage'.)",
"This error message was generated by an `errmessage'",
"command, so I can't give any explicit help.",
"Pretend that you're Miss Marple: Examine all clues,",
"and deduce the truth by inspired guesses.",
"Enormous ",
" has been reduced",
"Font metric dimensions must be less than 2048pt.",
"charlist",
"ligtable",
"extensible",
"headerbyte",
"fontdimen",
"Invalid code has been replaced by 0",
"I was looking for a number between 0 and 255, or for a",
"string of length 1. Didn't find it; will use 0 instead.",
"Character ",
"||",
"code ",
" is already ",
"in a ligtable",
"in a charlist",
"It's not legal to label a character more than once.",
"Improper location",
"I was looking for a known, positive number.",
"For safety's sake I'll ignore the present command.",
"A colon should follow a headerbyte or fontdimen location.",
"Illegal ligtable step",
"I was looking for `=:' or `kern' here.",
"ligtable size",
"=:",
"=:|",
"=:|>",
"|=:",
"|=:>",
"|=:|",
"|=:|>",
"|=:|>>",
"kern",
"Too far to skip",
"At most 127 lig/kern steps can separate skipto1 from 1::.",
"Improper kern",
"The amount of kern should be a known numeric value.",
"I'm processing `extensible c: t,m,b,r'.",
"Improper font parameter",
"(some ",
" values had to be adjusted by as much as ",
"pt)",
"(illegal design size has been changed to 128pt)",
".tfm",
"file name for font metrics",
"Font metrics written on ",
"(local label ",
":: was missing)",
"(a font metric dimension",
" font metric dimensions",
" had to be decreased)",
" METAFONT output ",
".gf",
"gf",
" (just shipped out)",
"(There's unbounded black in character shipped out!)",
"special",
"numspecial",
"Unsuitable expression",
"The expression shown above has the wrong type to be output.",
"title ",
"Output written on ",
" character",
", ",
" bytes).",
" (INIMF)",
" strings of total length ",
" memory locations dumped; current usage is ",
" symbolic tokens",
" (preloaded base=",
"base file name",
"Beginning to dump on file ",
"Transcript written on ",
" )",
"(end occurred when ",
" on line ",
" was incomplete)",
"(see the transcript file for additional information)",
"(dump is performed only by INIMF)",
"debug # (-1 to exit):",
];
