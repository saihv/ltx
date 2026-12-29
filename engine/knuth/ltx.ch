Our changes to tex.web, applied after etex.ch, in the form its author asks for:
this file says what is replaced, and the two master files are never edited.

The pdfTeX primitives are not written here. Each place that must know of them calls
a procedure whose name begins with ltx_, and those are in src/primitives.rs. Their
command modifiers start at |ltx_base|, above any that TeX or e-TeX use. |ltx_on| is
false when Knuth's tests run, and then this program behaves as his does.

--- Longer file names.

@x
@!file_name_size=40; {file names shouldn't be longer than this}
@y
@!file_name_size=1000; {file names shouldn't be longer than this}
@z

--- Room for the names that LaTeX and its packages define.

@x
@d hash_size=2100 {maximum number of control sequences; it should be at most
@y
@d hash_size=262144 {maximum number of control sequences; it should be at most
@z

--- A prime about 85% of that.

@x
@d hash_prime=1777 {a prime number equal to about 85\pct! of |hash_size|}
@y
@d hash_prime=222823 {a prime number equal to about 85\pct! of |hash_size|}
@z

--- Bytes outside ASCII pass through unchanged, as UTF-8 needs.

@x
for i:=0 to @'37 do xchr[i]:=' ';
for i:=@'177 to @'377 do xchr[i]:=' ';
@y
for i:=0 to @'37 do xchr[i]:=chr(i);
for i:=@'177 to @'377 do xchr[i]:=chr(i);
@z

--- They are also printed as they are.

@x
  (k<" ")or(k>"~")
@y
  ((k<" ")or(k>"~"))and not(ltx_on and((k>=128)or(k=9)or(k=11)))
@z

--- Errors are told, not only printed.

@x
print_char("."); show_context;
if interaction=error_stop_mode then
@y
print_char(".");
if looking then ltx_before_context;
show_context;
if looking then ltx_error;
if interaction=error_stop_mode then
@z

--- Pointers are 32 bits wide here, so memory may be larger than 65535 words.

@x
@d max_halfword==65535 {largest allowable value in a |halfword|}
@y
@d max_halfword==@"FFFFFFF {largest allowable value in a |halfword|}
@z

--- Font numbers fit in 16 bits, so there may be more than 256 fonts. Each has a name.

@x
if (font_base<min_quarterword)or(font_max>max_quarterword) then bad:=15;
if font_max>font_base+256 then bad:=16;
@y
if font_max>9000 then bad:=15;
@z

--- Someone may be watching: |looking| notes where in the source each node came from.

@x
get_node:=r;
exit:end;
@y
get_node:=r;
if looking then ltx_tag(r);
exit:end;
@z

--- 

@x
@d acc_kern=2 {|subtype| of kern nodes from accents}
@y
@d acc_kern=2 {|subtype| of kern nodes from accents}
@d auto_kern=5 {|subtype| of kerns between letters that ask for them}
@d left_margin=3 {|subtype| of kerns that put a letter in the margin}
@d right_margin=4
@d is_margin(#)==(not is_char_node(#) and (type(#)=kern_node) and ((subtype(#)=left_margin)or(subtype(#)=right_margin)))
@z

--- 

@x
  if subtype(p)<>normal then print_char(" ");
@y
  if (subtype(p)<>normal)and not is_margin(p) then print_char(" ");
@z

--- 

@x
  if subtype(p)=acc_kern then print(" (for accent)");
@y
  if subtype(p)=acc_kern then print(" (for accent)");
  if subtype(p)=left_margin then print(" (left margin)");
  if subtype(p)=right_margin then print(" (right margin)")
  else if subtype(p)=auto_kern then print(" (for \pdfprependkern/\pdfappendkern)");
@z

--- 

@x
  begin @<Make a copy of node |p| in node |r|@>;
@y
  begin @<Make a copy of node |p| in node |r|@>;
  if looking then ltx_same_tag(r,p);
@z

--- 

@x
  {begins table of 257 permanent font identifiers}
@d undefined_control_sequence=frozen_null_font+257 {dummy location}
@y
  {begins table of 9001 permanent font identifiers}
@d undefined_control_sequence=frozen_null_font+9001 {dummy location}
@z

--- Parameters that hold tokens.

@x
@d etex_toks=etex_toks_base+1 {end of \eTeX's token list parameters}
@y
@d ltx_base=100 {the first modifier that is ours}
@d ltx_toks_base=etex_toks_base+1
@d etex_toks=ltx_toks_base+4 {end of our token list parameters}
@z

--- 

@x
  othercases print_esc("errhelp")
@y
  err_help_loc: print_esc("errhelp");
  othercases ltx_print(assign_toks,chr_code)
@z

--- Parameters that hold integers.

@x
@d int_pars=etex_int_pars {total number of integer parameters}
@y
@d ltx_int_pars=etex_int_pars {the first of ours}
@d int_pars=ltx_int_pars+48 {total number of integer parameters}
@z

--- 

@x
othercases print("[unknown integer parameter!]")
@y
othercases ltx_print(assign_int,int_base+n)
@z

--- The clock.

@x
begin sys_time:=12*60;
sys_day:=4; sys_month:=7; sys_year:=1776;  {self-evident truths}
@y
begin sys_time:=12*60;
sys_day:=4; sys_month:=7; sys_year:=1776;  {self-evident truths}
if ltx_on then ltx_date;
@z

--- Parameters that hold dimensions.

@x
@d dimen_pars=21 {total number of dimension parameters}
@y
@d ltx_dimen_pars=21 {the first of ours}
@d dimen_pars=ltx_dimen_pars+16 {total number of dimension parameters}
@z

--- 

@x
othercases print("[unknown dimen parameter!]")
@y
othercases ltx_print(assign_dimen,dimen_base+n)
@z

--- Fonts can be made from others too, globally if asked.

@x
def_font: print_esc("font");
@y
def_font: if chr_code>=ltx_base then ltx_print(cmd,chr_code) else print_esc("font");
@z

--- 

@x
@<Print the font identifier for |font(p)|@>=
print_esc(font_id_text(font(p)))
@y
@<Print the font identifier for |font(p)|@>=
begin print_esc(font_id_text(font(p)));
if ltx_on then ltx_print_spread(font(p));
end
@z

--- A level of input is not a file until one is opened.

@x
line_stack[index]:=line; start:=first; state:=mid_line;
@y
line_stack[index]:=line; start:=first; state:=mid_line;
if looking then ltx_new_level;
@z

--- Knowing when a control sequence is being put together, for \ifincsname.

@x
begin r:=get_avail; p:=r; {head of the list of characters}
repeat get_x_token;
if cur_cs=0 then store_new_token(cur_tok);
until cur_cs<>0;
@y
begin r:=get_avail; p:=r; {head of the list of characters}
incr(in_csname);
repeat get_x_token;
if cur_cs=0 then store_new_token(cur_tok);
until cur_cs<>0;
decr(in_csname);
@z

--- 

@x
label restart,done;
begin restart: get_next;
@^inner loop@>
if cur_cmd<=max_command then goto done;
if cur_cmd>=call then
  if cur_cmd<end_template then macro_call
@y
label restart,done;
var r:boolean;
begin r:=at_rest;
restart: get_next;
@^inner loop@>
if cur_cmd<=max_command then goto done;
at_rest:=false;
if cur_cmd>=call then
  if cur_cmd<end_template then macro_call
@z

--- 

@x
else expand;
goto restart;
done: if cur_cs=0 then cur_tok:=(cur_cmd*@'400)+cur_chr
else cur_tok:=cs_token_flag+cur_cs;
end;

@ The |get_x_token| procedure is essentially equivalent to two consecutive
@y
else expand;
at_rest:=r;
goto restart;
done: if cur_cs=0 then cur_tok:=(cur_cmd*@'400)+cur_chr
else cur_tok:=cs_token_flag+cur_cs;
end;

@ The |get_x_token| procedure is essentially equivalent to two consecutive
@z

--- A document may never end.

@x
begin save_scanner_status:=scanner_status; save_warning_index:=warning_index;
warning_index:=cur_cs; ref_count:=cur_chr; r:=link(ref_count); n:=0;
@y
begin save_scanner_status:=scanner_status; save_warning_index:=warning_index;
decr(fuel); if fuel<0 then ltx_look_at_clock;
warning_index:=cur_cs; ref_count:=cur_chr; r:=link(ref_count); n:=0;
@z

--- etex.ch counts how deep expressions nest, and leaves the limit to us. The rest is ours.

@x
@!cur_val:integer; {value returned by numeric scanners}
@y
@!cur_val:integer; {value returned by numeric scanners}
@!expand_depth_count:integer; {how deep expressions are nested}
@!ltx_on:boolean; {are the primitives of \pdfTeX\ available?}
@!open_links:integer; {links begun and not ended on this page}
@!at_rest:boolean; {is |main_control| waiting for a token, with nothing half done?}
@!resuming:boolean; {does |main_control| go on from a checkpoint?}
@!kerning:boolean; {are kerns put between letters?}
@!looking:boolean; {is someone watching where things go?}
@!fuel:integer; {macros to go until we look at the clock}
@!in_csname:integer; {how many times are we between \.{\\csname} and \.{\\endcsname}?}
@z

--- 

@x
last_item: @<Fetch an item in the current node, if appropriate@>;
@y
last_item: if m>=ltx_base then ltx_last_item(m)
  else @<Fetch an item in the current node, if appropriate@>;
@z

--- Internal quantities.

@x
  othercases print_esc("badness")
@y
  badness_code: print_esc("badness");
  othercases ltx_print(last_item,chr_code)
@z

--- 

@x
if m=0 then scanned_result(hyphen_char[cur_val])(int_val)
@y
if m>=ltx_base then ltx_font_int(m)
else if m=0 then scanned_result(hyphen_char[cur_val])(int_val)
@z

--- A pixel is as large as \pdfpxdimen says.

@x
else if scan_keyword("ex") then v:=(@<The x-height for |cur_font|@>)
@.ex@>
else goto not_found;
@y
else if scan_keyword("ex") then v:=(@<The x-height for |cur_font|@>)
@.ex@>
else if not ltx_on then goto not_found
else if scan_keyword("px") then v:=ltx_pixel
else goto not_found;
@z

--- 

@x
  othercases print_esc("jobname")
@y
  job_name_code: print_esc("jobname");
  othercases ltx_print(convert,chr_code)
@z

--- Expandable commands.

@x
begin c:=cur_chr; @<Scan the argument for command |c|@>;
@y
label exit;
begin c:=cur_chr;
if c>=ltx_base then
  begin ltx_convert(c); return;
  end;
@<Scan the argument for command |c|@>;
@z

--- 

@x
selector:=old_setting; link(garbage):=str_toks(b); ins_list(link(temp_head));
end;
@y
selector:=old_setting; link(garbage):=str_toks(b); ins_list(link(temp_head));
exit:end;
@z

--- A name with spaces comes in quotes, so that it can be used in another.

@x
job_name_code: print(job_name);
@y
job_name_code: if ltx_on then ltx_print_job else print(job_name);
@z

--- Conditions.

@x
  othercases print_esc("if")
  endcases;
end;
@y
  if_char_code:print_esc("if");
  othercases ltx_print(if_test,chr_code mod unless_code)
  endcases;
end;
@z

--- Conditions.

@x
if_case_code: @<Select the appropriate case
  and |return| or |goto common_ending|@>;
@y
21,22,23,24: b:=ltx_if(this_if);
if_case_code: @<Select the appropriate case
  and |return| or |goto common_ending|@>;
@z

--- 

@x
begin a_make_name_string:=make_name_string;
end;
@y
begin if ltx_on then a_make_name_string:=ltx_found_name
else a_make_name_string:=make_name_string;
end;
@z

--- File names may have spaces, in quotes or braces, and areas end with a slash.

@x
@p procedure scan_file_name;
label done;
begin name_in_progress:=true; begin_name;
@y
@p procedure scan_file_name;
label done,exit;
begin if ltx_on then
  begin ltx_scan_file_name; return;
  end;
name_in_progress:=true; begin_name;
@z

--- 

@x
done: end_name; name_in_progress:=false;
end;
@y
done: end_name; name_in_progress:=false;
exit:end;
@z

--- The name of the job need not be that of the first file.

@x
  begin job_name:=cur_name; open_log_file;
@y
  begin job_name:=cur_name;
  if ltx_on then ltx_name_job;
  open_log_file;
@z

--- 

@x
    begin p:=get_avail; font(p):=f; character(p):=qi(c);
@y
    begin p:=get_avail; font(p):=f; character(p):=qi(c);
    if looking then ltx_tag(p);
@z

--- A link that is open goes on in the next line.

@x
left_edge:=cur_h;
while p<>null do @<Output node |p| for |hlist_out| and move to the next node,
@y
left_edge:=cur_h;
if open_links>0 then ltx_line(this_box);
while p<>null do @<Output node |p| for |hlist_out| and move to the next node,
@z

--- There can be more than 256 fonts.

@x
else  begin dvi_out(fnt1); dvi_out(f-font_base-1);
  end;
@y
else if f<=256+font_base then
  begin dvi_out(fnt1); dvi_out(f-font_base-1);
  end
else  begin dvi_out(fnt1+1); dvi_out((f-font_base-1) div 256);
  dvi_out((f-font_base-1) mod 256);
  end;
@z

--- Pages go to the PDF, one at a time.

@x
@<Ship box |p| out@>;
@y
@<Ship box |p| out@>;
if ltx_on then ltx_ship_page(p);
@z

--- 

@x
cur_v:=height(p)+v_offset; temp_ptr:=p;
@y
if ltx_on then ltx_begin_page(p);
cur_v:=height(p)+v_offset; temp_ptr:=p;
@z

--- 

@x
p:=get_avail; character(p):=c; font(p):=f; list_ptr(b):=p; char_box:=b;
@y
p:=get_avail; character(p):=c; font(p):=f; list_ptr(b):=p; char_box:=b;
if looking then ltx_tag(p);
@z

--- 

@x
begin pack_begin_line:=mode_line; {this is for over/underfull box messages}
@<Get ready to start line breaking@>;
@y
begin pack_begin_line:=mode_line; {this is for over/underfull box messages}
@<Get ready to start line breaking@>;
spreading:=false; protruding:=false;
if ltx_on then ltx_begin_lines;
@z

--- 

@x
@<Clean up the memory by removing the break nodes@>;
pack_begin_line:=0;
end;
@y
@<Clean up the memory by removing the break nodes@>;
pack_begin_line:=0;
if looking then ltx_end_lines;
end;
@z

--- Fonts that stretch: lines have two more widths, how much their letters could grow and shrink.

@x
@d delta_node_size=7 {number of words in a delta node}
@y
@d delta_node_size=9 {number of words in a delta node}
@z

--- 

@x
@d do_all_six(#)==#(1);#(2);#(3);#(4);#(5);#(6)
@y
@d do_all_six(#)==#(1);#(2);#(3);#(4);#(5);#(6)
@d do_all_widths(#)==do_all_six(#);#(7);#(8)
@z

--- 

@x
@!active_width:array[1..6] of scaled;
@y
@!prev_p:pointer; {the node before |cur_p|, or not far before}
@!spreading:boolean; {may letters stretch in this paragraph?}
@!protruding:boolean; {may letters stand out into the margin?}
@!disc_stretch,@!disc_shrink:scaled; {to go with |disc_width|}
@!active_width:array[1..8] of scaled;
@z

--- 

@x
@!cur_active_width:array[1..6] of scaled; {distance from current active node}
@y
@!cur_active_width:array[1..8] of scaled; {distance from current active node}
@z

--- 

@x
@!background:array[1..6] of scaled; {length of an ``empty'' line}
@y
@!background:array[1..8] of scaled; {length of an ``empty'' line}
@z

--- 

@x
@!break_width:array[1..6] of scaled; {length being computed after current break}
@y
@!break_width:array[1..8] of scaled; {length being computed after current break}
@z

--- 

@x
do_all_six(copy_to_cur_active);
@y
do_all_widths(copy_to_cur_active);
@z

--- 

@x
  begin do_all_six(update_width);
@y
  begin do_all_widths(update_width);
@z

--- 

@x
begin no_break_yet:=false; do_all_six(set_break_width_to_background);
@y
begin no_break_yet:=false; do_all_widths(set_break_width_to_background);
@z

--- 

@x
  @<Subtract the width of node |v| from |break_width|@>;
@y
  @<Subtract the width of node |v| from |break_width|@>;
  if spreading then ltx_spread(3,v);
@z

--- 

@x
  begin @<Add the width of node |s| to |break_width|@>;
@y
  begin @<Add the width of node |s| to |break_width|@>;
  if spreading then ltx_spread(1,s);
@z

--- 

@x
break_width[1]:=break_width[1]+disc_width;
@y
break_width[1]:=break_width[1]+disc_width;
break_width[7]:=break_width[7]+disc_stretch;
break_width[8]:=break_width[8]+disc_shrink;
@z

--- 

@x
  begin do_all_six(convert_to_break_width);
@y
  begin do_all_widths(convert_to_break_width);
@z

--- 

@x
  begin do_all_six(store_break_width);
@y
  begin do_all_widths(store_break_width);
@z

--- 

@x
  do_all_six(new_delta_to_break_width);
@y
  do_all_widths(new_delta_to_break_width);
@z

--- 

@x
  do_all_six(new_delta_from_break_width);
@y
  do_all_widths(new_delta_from_break_width);
@z

--- 

@x
shortfall:=line_width-cur_active_width[1]; {we're this much too short}
@y
shortfall:=line_width-cur_active_width[1]; {we're this much too short}
if spreading or protruding then shortfall:=ltx_shortfall(shortfall,r);
@z

--- 

@x
    begin do_all_six(downdate_width);
@y
    begin do_all_widths(downdate_width);
@z

--- 

@x
    begin do_all_six(update_width);
@y
    begin do_all_widths(update_width);
@z

--- 

@x
    do_all_six(combine_two_deltas);
@y
    do_all_widths(combine_two_deltas);
@z

--- 

@x
  begin do_all_six(update_active);
@y
  begin do_all_widths(update_active);
@z

--- 

@x
  do_all_six(copy_to_cur_active);
@y
  do_all_widths(copy_to_cur_active);
@z

--- 

@x
@!prev_p:pointer; {helps to determine when glue nodes are breakpoints}
@y
{|prev_p| is global now}
@z

--- 

@x
do_all_six(store_background);@/
@y
do_all_widths(store_background);@/
@z

--- 

@x
passive:=null; printed_node:=temp_head; pass_number:=0;
@y
if ltx_on then ltx_begin_pass;
passive:=null; printed_node:=temp_head; pass_number:=0;
@z

--- 

@x
kern_node: if subtype(cur_p)=explicit then kern_break
  else act_width:=act_width+width(cur_p);
@y
kern_node: if subtype(cur_p)=explicit then kern_break
  else begin act_width:=act_width+width(cur_p);
    if spreading then ltx_spread(0,cur_p);
    end;
@z

--- 

@x
ligature_node: begin f:=font(lig_char(cur_p));
  act_width:=act_width+char_width(f)(char_info(f)(character(lig_char(cur_p))));
@y
ligature_node: begin f:=font(lig_char(cur_p));
  act_width:=act_width+char_width(f)(char_info(f)(character(lig_char(cur_p))));
  if spreading then ltx_spread(0,cur_p);
@z

--- 

@x
begin prev_p:=cur_p;
repeat f:=font(cur_p);
act_width:=act_width+char_width(f)(char_info(f)(character(cur_p)));
cur_p:=link(cur_p);
@y
begin repeat prev_p:=cur_p; f:=font(cur_p);
act_width:=act_width+char_width(f)(char_info(f)(character(cur_p)));
if spreading then ltx_spread(0,cur_p);
cur_p:=link(cur_p);
@z

--- 

@x
begin s:=pre_break(cur_p); disc_width:=0;
@y
begin s:=pre_break(cur_p); disc_width:=0; disc_stretch:=0; disc_shrink:=0;
@z

--- 

@x
else  begin repeat @<Add the width of node |s| to |disc_width|@>;
@y
else  begin repeat @<Add the width of node |s| to |disc_width|@>;
    if spreading then ltx_spread(2,s);
@z

--- 

@x
  act_width:=act_width+disc_width;
  try_break(hyphen_penalty,hyphenated);
  act_width:=act_width-disc_width;
@y
  act_width:=act_width+disc_width;
  active_width[7]:=active_width[7]+disc_stretch;
  active_width[8]:=active_width[8]+disc_shrink;
  try_break(hyphen_penalty,hyphenated);
  act_width:=act_width-disc_width;
  active_width[7]:=active_width[7]-disc_stretch;
  active_width[8]:=active_width[8]-disc_shrink;
@z

--- 

@x
  begin @<Add the width of node |s| to |act_width|@>;
  decr(r); s:=link(s);
@y
  begin @<Add the width of node |s| to |act_width|@>;
  if spreading then ltx_spread(0,s);
  decr(r); s:=link(s);
@z

--- 

@x
    begin delete_glue_ref(glue_ptr(q));
    glue_ptr(q):=right_skip;
@y
    begin if ltx_on then q:=ltx_right_margin(q,false);
    delete_glue_ref(glue_ptr(q));
    glue_ptr(q):=right_skip;
@z

--- Letters in the margin.

@x
@<Put the \(r)\.{\\rightskip} glue after node |q|@>;
done:
@y
if ltx_on then q:=ltx_right_margin(q,disc_break);
@<Put the \(r)\.{\\rightskip} glue after node |q|@>;
done:
@z

--- 

@x
r:=link(q); link(q):=null; q:=link(temp_head); link(temp_head):=r;
@y
r:=link(q); link(q):=null; q:=link(temp_head); link(temp_head):=r;
if ltx_on then q:=ltx_left_margin(q);
@z

--- 

@x
adjust_tail:=adjust_head; just_box:=hpack(q,cur_width,exactly);
@y
if spreading then ltx_expand(q,cur_width);
adjust_tail:=adjust_head; just_box:=hpack(q,cur_width,exactly);
@z

--- 

@x
shift_amount(just_box):=cur_indent

@ Penalties between the lines of a paragraph come from club and widow lines,
@y
shift_amount(just_box):=cur_indent;
if looking then ltx_tag_line(just_box)

@ Penalties between the lines of a paragraph come from club and widow lines,
@z

--- 

@x
    font(t):=hf; character(t):=#;
@y
    font(t):=hf; character(t):=#; if looking then ltx_tag(t);
@z

--- Languages such as German need more than 255; a trie has room for 65535.

@x
    if u=max_quarterword then
@y
    if (u=max_quarterword)and not ltx_on then
@z

--- LaTeX splits pages that have such glue in them, and asks for no error.

@x
    begin@t@>@;@/
    print_err("Infinite glue shrinkage found in box being split");@/
@.Infinite glue shrinkage...@>
    help4("The box you are \vsplitting contains some infinitely")@/
      ("shrinkable glue, e.g., `\vss' or `\vskip 0pt minus 1fil'.")@/
      ("Such glue doesn't belong there; but you can safely proceed,")@/
      ("since the offensive shrinkability has been made finite.");
    error; r:=new_spec(q); shrink_order(r):=normal; delete_glue_ref(q);
@y
    begin if not ltx_forgives then
      begin print_err("Infinite glue shrinkage found in box being split");@/
@.Infinite glue shrinkage...@>
      help4("The box you are \vsplitting contains some infinitely")@/
        ("shrinkable glue, e.g., `\vss' or `\vskip 0pt minus 1fil'.")@/
        ("Such glue doesn't belong there; but you can safely proceed,")@/
        ("since the offensive shrinkability has been made finite.");
      error;
      end;
    r:=new_spec(q); shrink_order(r):=normal; delete_glue_ref(q);
@z

--- Between commands, when nothing is half done, is when a run can be kept and resumed.

@x
begin if every_job<>null then begin_token_list(every_job,every_job_text);
big_switch: get_x_token;@/
@y
begin if (every_job<>null)and not resuming then
  begin_token_list(every_job,every_job_text);
resuming:=false;
big_switch: at_rest:=true; get_x_token; at_rest:=false;@/
@z

--- The space after a letter may be the letter's own.

@x
hmode+spacer: if space_factor=1000 then goto append_normal_space
@y
hmode+spacer: if space_factor=1000 then goto append_normal_space
  else if ltx_on and ltx_spacing then goto append_normal_space
@z

--- 

@x
fast_get_avail(lig_stack); font(lig_stack):=main_f; cur_l:=qi(cur_chr);
@y
fast_get_avail(lig_stack); font(lig_stack):=main_f; cur_l:=qi(cur_chr);
if looking then ltx_tag(lig_stack);
@z

--- Letters may have kerns of their own, whatever they are next to.

@x
cur_q:=tail;
if cancel_boundary then
@y
if ltx_on then kerning:=ltx_kerning(cur_l) else kerning:=false;
cur_q:=tail;
if cancel_boundary then
@z

--- 

@x
  link(cur_q):=main_p; tail:=main_p; ligature_present:=false;
@y
  if kerning then cur_q:=ltx_kern_ligature(cur_q);
  link(cur_q):=main_p; tail:=main_p; ligature_present:=false;
@z

--- 

@x
fast_get_avail(lig_stack); font(lig_stack):=main_f;
@y
fast_get_avail(lig_stack); font(lig_stack):=main_f;
if looking then ltx_tag(lig_stack);
@z

--- 

@x
if char_tag(main_i)<>lig_tag then goto main_loop_wrapup;
if cur_r=non_char then goto main_loop_wrapup;
@y
if kerning then
  begin main_k:=ltx_kern_between(cur_l,cur_r);
  if main_k<>0 then
    begin wrapup(rt_hit); tail_append(new_kern(main_k)); subtype(tail):=auto_kern;
    goto main_loop_move;
    end;
  end;
if char_tag(main_i)<>lig_tag then goto main_loop_wrapup;
if cur_r=non_char then goto main_loop_wrapup;
@z

--- 

@x
link(tail):=temp_ptr; tail:=temp_ptr;
goto big_switch
@y
if ltx_on then ltx_adjust_space;
link(tail):=temp_ptr; tail:=temp_ptr;
goto big_switch
@z

--- Leaving vertical mode, or doing nothing.

@x
hmode+start_par,mmode+start_par: indent_in_hmode;
@y
hmode+start_par,mmode+start_par: if cur_chr<>2 then indent_in_hmode;
@z

--- Unboxed lines are lines no more.

@x
done:
while link(tail)<>null do tail:=link(tail);
exit:end;
@y
done:
while link(tail)<>null do
  begin p:=link(tail);
  if is_margin(p) then
    begin link(tail):=link(p); free_node(p,small_node_size);
    end
  else tail:=p;
  end;
exit:end;
@z

--- 

@x
assign_font_int: begin n:=cur_chr; scan_font_ident; f:=cur_val;
@y
assign_font_int: if cur_chr>=ltx_base then ltx_set_font_int(cur_chr)
else begin n:=cur_chr; scan_font_ident; f:=cur_val;
@z

--- 

@x
assign_font_int: if chr_code=0 then print_esc("hyphenchar")
  else print_esc("skewchar");
@y
assign_font_int: if chr_code>=ltx_base then ltx_print(cmd,chr_code)
  else if chr_code=0 then print_esc("hyphenchar")
  else print_esc("skewchar");
@z

--- 

@x
def_font: new_font(a);
@y
def_font: if cur_chr>=ltx_base then ltx_copy_font(a) else new_font(a);
@z

--- 

@x
  undump(min_quarterword)(max_quarterword)(hyf_next[k]);
@y
  undump(min_quarterword)(trie_op_size)(hyf_next[k]);
@z

--- There is no other output file.

@x
wake_up_terminal; @<Finish the \.{DVI} file@>;
@y
wake_up_terminal;
if ltx_on then ltx_finish
else begin @<Finish the \.{DVI} file@>;
  end;
@z

--- 

@x
@d open_node=0 {|subtype| in whatsits that represent files to \.{\\openout}}
@y
@d ltx_node_size=5 {one word, then width, depth, height as in a box, then our own}
@d is_sized(#)==((subtype(#)>=ltx_base)and(subtype(#)<ltx_base+2)) {forms and images take room}
@d open_node=0 {|subtype| in whatsits that represent files to \.{\\openout}}
@z

--- Extensions proper.

@x
  othercases print("[unknown extension!]")
@y
  othercases ltx_print(extension,chr_code)
@z

--- 

@x
othercases confusion("ext1")
@y
othercases ltx_extension(cur_chr)
@z

--- 

@x
othercases print("whatsit?")
@y
othercases ltx_show_node(p)
@z

--- 

@x
othercases confusion("ext2")
@y
othercases begin r:=get_node(ltx_node_size); words:=ltx_node_size;
  end
@z

--- 

@x
othercases confusion("ext3")
@y
othercases free_node(p,ltx_node_size)
@z

--- 

@x
@ @<Incorporate a whatsit node into a vbox@>=do_nothing
@y
@ @<Incorporate a whatsit node into a vbox@>=
if is_sized(p) then
  begin x:=x+d+height(p); d:=depth(p);
  if width(p)>w then w:=width(p);
  end
@z

--- 

@x
@ @<Incorporate a whatsit node into an hbox@>=do_nothing
@y
@ @<Incorporate a whatsit node into an hbox@>=
if is_sized(p) then
  begin x:=x+width(p);
  if height(p)>h then h:=height(p);
  if depth(p)>d then d:=depth(p);
  end
@z

--- 

@x
@ @<Let |d| be the width of the whatsit |p|@>=d:=0
@y
@ @<Let |d| be the width of the whatsit |p|@>=if is_sized(p) then d:=width(p)@+else d:=0
@z

--- 

@x
@<Advance \(p)past a whatsit node in the \(l)|line_break| loop@>=@+
adv_past(cur_p)
@y
@<Advance \(p)past a whatsit node in the \(l)|line_break| loop@>=
begin adv_past(cur_p);
if is_sized(cur_p) then act_width:=act_width+width(cur_p);
end
@z

--- Whatsits that take room do so on pages and lines too.

@x
@ @<Prepare to move whatsit |p| to the current page, then |goto contribute|@>=
goto contribute
@y
@ @<Prepare to move whatsit |p| to the current page, then |goto contribute|@>=
begin if is_sized(p) then
  begin page_total:=page_total+page_depth+height(p); page_depth:=depth(p);
  end;
goto contribute;
end
@z

--- 

@x
@ @<Process whatsit |p| in |vert_break| loop, |goto not_found|@>=
goto not_found
@y
@ @<Process whatsit |p| in |vert_break| loop, |goto not_found|@>=
begin if is_sized(p) then
  begin cur_height:=cur_height+prev_dp+height(p); prev_dp:=depth(p);
  end;
goto not_found;
end
@z

--- 

@x
@ @<Output the whatsit node |p| in a vlist@>=
out_what(p)
@y
@ @<Output the whatsit node |p| in a vlist@>=
begin temp_ptr:=this_box; out_what(p);
if is_sized(p) then cur_v:=cur_v+height(p)+depth(p);
end
@z

--- 

@x
@ @<Output the whatsit node |p| in an hlist@>=
out_what(p)
@y
@ @<Output the whatsit node |p| in an hlist@>=
begin temp_ptr:=this_box; out_what(p);
if is_sized(p) then cur_h:=cur_h+width(p);
end
@z

--- 

@x
othercases confusion("ext4")
@y
othercases ltx_out_node(p)
@z

--- Not only files can be immediate.

@x
if (cur_cmd=extension)and(cur_chr<=close_node) then
@y
if (cur_cmd=extension)and(cur_chr>=ltx_base) then ltx_immediate
else if (cur_cmd=extension)and(cur_chr<=close_node) then
@z

--- 

@x
  @<Generate all \eTeX\ primitives@>@;
  incr(loc); eTeX_mode:=1; {enter extended mode}
@y
  @<Generate all \eTeX\ primitives@>@;
  if ltx_on then ltx_primitives;
  incr(loc); eTeX_mode:=1; {enter extended mode}
@z

--- 

@x
if_cs_code:begin n:=get_avail; p:=n; {head of the list of characters}
  repeat get_x_token;
  if cur_cs=0 then store_new_token(cur_tok);
  until cur_cs<>0;
@y
if_cs_code:begin n:=get_avail; p:=n; {head of the list of characters}
  incr(in_csname);
  repeat get_x_token;
  if cur_cs=0 then store_new_token(cur_tok);
  until cur_cs<>0;
  decr(in_csname);
@z
