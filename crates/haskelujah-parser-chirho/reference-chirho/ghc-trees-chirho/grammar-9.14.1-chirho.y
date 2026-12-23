-- For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

-- The tokens and productions of GHC 9.14.1's `compiler/GHC/Parser.y`, without its actions.
-- `ghc_trees_chirho.py` writes this file.

%start module
%start signature
%start importdecl
%start e_stmt
%start topdecl
%start exp
%start pat
%start sigdecl
%start maybe_stmt
%start identifier
%start ktype
%start backpack
%partial header
%token '_' {}
%token 'as' {}
%token 'case' {}
%token 'class' {}
%token 'data' {}
%token 'default' {}
%token 'deriving' {}
%token 'else' {}
%token 'hiding' {}
%token 'if' {}
%token 'import' {}
%token 'in' {}
%token 'infix' {}
%token 'infixl' {}
%token 'infixr' {}
%token 'instance' {}
%token 'let' {}
%token 'module' {}
%token 'newtype' {}
%token 'of' {}
%token 'qualified' {}
%token 'then' {}
%token 'type' {}
%token 'where' {}
%token 'forall' {}
%token 'foreign' {}
%token 'export' {}
%token 'label' {}
%token 'dynamic' {}
%token 'safe' {}
%token 'interruptible' {}
%token 'unsafe' {}
%token 'family' {}
%token 'role' {}
%token 'stdcall' {}
%token 'ccall' {}
%token 'capi' {}
%token 'prim' {}
%token 'javascript' {}
%token 'proc' {}
%token 'rec' {}
%token 'group' {}
%token 'by' {}
%token 'using' {}
%token 'pattern' {}
%token 'static' {}
%token 'stock' {}
%token 'anyclass' {}
%token 'via' {}
%token 'splice' {}
%token 'quote' {}
%token 'unit' {}
%token 'signature' {}
%token 'dependency' {}
%token '{-# INLINE' {}
%token '{-# OPAQUE' {}
%token '{-# SPECIALISE' {}
%token '{-# SPECIALISE_INLINE' {}
%token '{-# SOURCE' {}
%token '{-# RULES' {}
%token '{-# SCC' {}
%token '{-# DEPRECATED' {}
%token '{-# WARNING' {}
%token '{-# UNPACK' {}
%token '{-# NOUNPACK' {}
%token '{-# ANN' {}
%token '{-# MINIMAL' {}
%token '{-# CTYPE' {}
%token '{-# OVERLAPPING' {}
%token '{-# OVERLAPPABLE' {}
%token '{-# OVERLAPS' {}
%token '{-# INCOHERENT' {}
%token '{-# COMPLETE' {}
%token '#-}' {}
%token '..' {}
%token ':' {}
%token '::' {}
%token '=' {}
%token '\\' {}
%token 'lcase' {}
%token 'lcases' {}
%token '|' {}
%token '<-' {}
%token '->' {}
%token '->.' {}
%token TIGHT_INFIX_AT {}
%token '=>' {}
%token '-' {}
%token PREFIX_TILDE {}
%token PREFIX_BANG {}
%token PREFIX_MINUS {}
%token '*' {}
%token '-<' {}
%token '>-' {}
%token '-<<' {}
%token '>>-' {}
%token '.' {}
%token PREFIX_PROJ {}
%token TIGHT_INFIX_PROJ {}
%token PREFIX_AT {}
%token PREFIX_PERCENT {}
%token '{' {}
%token '}' {}
%token vocurly {}
%token vccurly {}
%token '[' {}
%token ']' {}
%token '(' {}
%token ')' {}
%token '(#' {}
%token '#)' {}
%token '(|' {}
%token '|)' {}
%token ';' {}
%token ',' {}
%token '`' {}
%token SIMPLEQUOTE {}
%token VARID {}
%token CONID {}
%token VARSYM {}
%token CONSYM {}
%token QVARID {}
%token QCONID {}
%token QVARSYM {}
%token QCONSYM {}
%token DO {}
%token MDO {}
%token IPDUPVARID {}
%token LABELVARID {}
%token CHAR {}
%token STRING {}
%token STRING_MULTI {}
%token INTEGER {}
%token RATIONAL {}
%token PRIMCHAR {}
%token PRIMSTRING {}
%token PRIMINTEGER {}
%token PRIMWORD {}
%token PRIMINTEGER8 {}
%token PRIMINTEGER16 {}
%token PRIMINTEGER32 {}
%token PRIMINTEGER64 {}
%token PRIMWORD8 {}
%token PRIMWORD16 {}
%token PRIMWORD32 {}
%token PRIMWORD64 {}
%token PRIMFLOAT {}
%token PRIMDOUBLE {}
%token '[|' {}
%token '[p|' {}
%token '[t|' {}
%token '[d|' {}
%token '|]' {}
%token '[||' {}
%token '||]' {}
%token PREFIX_DOLLAR {}
%token PREFIX_DOLLAR_DOLLAR {}
%token TH_TY_QUOTE {}
%token TH_QUASIQUOTE {}
%token TH_QQUASIQUOTE {}
identifier :: {()}
  : qvar {}
  | qcon {}
  | qvarop {}
  | qconop {}
  | '->' {}
backpack :: {()}
  : implicit_top units close {}
  | '{' units '}' {}
units :: {()}
  : units ';' unit {}
  | units ';' {}
  | unit {}
unit :: {()}
  : 'unit' pkgname 'where' unitbody {}
unitid :: {()}
  : pkgname {}
  | pkgname '[' msubsts ']' {}
msubsts :: {()}
  : msubsts ',' msubst {}
  | msubsts ',' {}
  | msubst {}
msubst :: {()}
  : modid '=' moduleid {}
  | modid VARSYM modid VARSYM {}
moduleid :: {()}
  : VARSYM modid VARSYM {}
  | unitid ':' modid {}
pkgname :: {()}
  : STRING {}
  | litpkgname {}
litpkgname_segment :: {()}
  : VARID {}
  | CONID {}
  | special_id {}
HYPHEN :: {()}
  : '-' {}
  | PREFIX_MINUS {}
  | VARSYM {}
litpkgname :: {()}
  : litpkgname_segment {}
  | litpkgname_segment HYPHEN litpkgname {}
mayberns :: {()}
  : {}
  | '(' rns ')' {}
rns :: {()}
  : rns ',' rn {}
  | rns ',' {}
  | rn {}
rn :: {()}
  : modid 'as' modid {}
  | modid {}
unitbody :: {()}
  : '{' unitdecls '}' {}
  | vocurly unitdecls close {}
unitdecls :: {()}
  : unitdecls ';' unitdecl {}
  | unitdecls ';' {}
  | unitdecl {}
unitdecl :: {()}
  : 'module' maybe_src modid maybe_warning_pragma maybeexports 'where' body {}
  | 'signature' modid maybe_warning_pragma maybeexports 'where' body {}
  | 'dependency' unitid mayberns {}
  | 'dependency' 'signature' unitid {}
signature :: {()}
  : 'signature' modid maybe_warning_pragma maybeexports 'where' body {}
module :: {()}
  : 'module' modid maybe_warning_pragma maybeexports 'where' body {}
  | body2 {}
missing_module_keyword :: {()}
  : {}
implicit_top :: {()}
  : {}
body :: {()}
  : '{' top '}' {}
  | vocurly top close {}
body2 :: {()}
  : '{' top '}' {}
  | missing_module_keyword top close {}
top :: {()}
  : semis top1 {}
top1 :: {()}
  : importdecls_semi topdecls_cs_semi {}
  | importdecls_semi topdecls_cs {}
  | importdecls {}
header :: {()}
  : 'module' modid maybe_warning_pragma maybeexports 'where' header_body {}
  | 'signature' modid maybe_warning_pragma maybeexports 'where' header_body {}
  | header_body2 {}
header_body :: {()}
  : '{' header_top {}
  | vocurly header_top {}
header_body2 :: {()}
  : '{' header_top {}
  | missing_module_keyword header_top {}
header_top :: {()}
  : semis header_top_importdecls {}
header_top_importdecls :: {()}
  : importdecls_semi {}
  | importdecls {}
maybeexports :: {()}
  : '(' exportlist ')' {}
  | {}
exportlist :: {()}
  : exportlist1 {}
  | {}
  | exportlist1 ',' {}
  | ',' {}
exportlist1 :: {()}
  : exportlist1 ',' export_cs {}
  | export_cs {}
export_cs :: {()}
  : export {}
export :: {()}
  : maybe_warning_pragma qcname_ext export_subspec {}
  | maybe_warning_pragma 'module' modid {}
  | maybe_warning_pragma 'pattern' qcon {}
  | maybe_warning_pragma 'default' qtycon {}
export_subspec :: {()}
  : {}
  | '(' qcnames ')' {}
qcnames :: {()}
  : {}
  | qcnames1 {}
qcnames1 :: {()}
  : qcnames1 ',' qcname_ext_w_wildcard {}
  | qcname_ext_w_wildcard {}
qcname_ext_w_wildcard :: {()}
  : qcname_ext {}
  | '..' {}
qcname_ext :: {()}
  : qcname {}
  | 'type' oqtycon {}
  | 'data' qvarcon {}
qcname :: {()}
  : qvar {}
  | oqtycon_no_varcon {}
semis1 :: {()}
  : semis1 ';' {}
  | ';' {}
semis :: {()}
  : semis ';' {}
  | {}
importdecls :: {()}
  : importdecls_semi importdecl {}
importdecls_semi :: {()}
  : importdecls_semi importdecl semis1 {}
  | {}
importdecl :: {()}
  : 'import' maybe_src maybe_splice maybe_safe optqualified maybe_pkg modid maybe_splice optqualified maybeas maybeimpspec {}
maybe_src :: {()}
  : '{-# SOURCE' '#-}' {}
  | {}
maybe_safe :: {()}
  : 'safe' {}
  | {}
maybe_splice :: {()}
  : 'splice' {}
  | 'quote' {}
  | {}
maybe_pkg :: {()}
  : STRING {}
  | {}
optqualified :: {()}
  : 'qualified' {}
  | {}
maybeas :: {()}
  : 'as' modid {}
  | {}
maybeimpspec :: {()}
  : impspec {}
  | {}
impspec :: {()}
  : '(' importlist ')' {}
  | 'hiding' '(' importlist ')' {}
importlist :: {()}
  : importlist1 {}
  | {}
  | importlist1 ',' {}
  | ',' {}
importlist1 :: {()}
  : importlist1 ',' import {}
  | import {}
import :: {()}
  : qcname_ext export_subspec {}
  | 'module' modid {}
  | 'pattern' qcon {}
prec :: {()}
  : {}
  | INTEGER {}
infix :: {()}
  : 'infix' {}
  | 'infixl' {}
  | 'infixr' {}
ops :: {()}
  : ops ',' op {}
  | op {}
topdecls :: {()}
  : topdecls_semi topdecl {}
topdecls_semi :: {()}
  : topdecls_semi topdecl semis1 {}
  | {}
topdecls_cs :: {()}
  : topdecls_cs_semi topdecl_cs {}
topdecls_cs_semi :: {()}
  : topdecls_cs_semi topdecl_cs semis1 {}
  | {}
topdecl_cs :: {()}
  : topdecl {}
topdecl :: {()}
  : cl_decl {}
  | ty_decl {}
  | standalone_kind_sig {}
  | inst_decl {}
  | stand_alone_deriving {}
  | role_annot {}
  | default_decl {}
  | 'foreign' fdecl {}
  | '{-# DEPRECATED' deprecations '#-}' {}
  | '{-# WARNING' warnings '#-}' {}
  | '{-# RULES' rules '#-}' {}
  | annotation {}
  | decl_no_th {}
  | infixexp {}
cl_decl :: {()}
  : 'class' tycl_hdr fds where_cls {}
default_decl :: {()}
  : 'default' opt_class '(' comma_types0 ')' {}
ty_decl :: {()}
  : 'type' type '=' ktype {}
  | 'type' 'family' type opt_tyfam_kind_sig opt_injective_info where_type_family {}
  | type_data_or_newtype capi_ctype tycl_hdr constrs maybe_derivings {}
  | type_data_or_newtype capi_ctype tycl_hdr opt_kind_sig gadt_constrlist maybe_derivings {}
  | 'data' 'family' type opt_datafam_kind_sig {}
standalone_kind_sig :: {()}
  : 'type' sks_vars '::' sigktype {}
sks_vars :: {()}
  : sks_vars ',' oqtycon {}
  | oqtycon {}
inst_decl :: {()}
  : 'instance' maybe_warning_pragma overlap_pragma inst_type where_inst {}
  | 'type' 'instance' ty_fam_inst_eqn {}
  | data_or_newtype 'instance' capi_ctype datafam_inst_hdr constrs maybe_derivings {}
  | data_or_newtype 'instance' capi_ctype datafam_inst_hdr opt_kind_sig gadt_constrlist maybe_derivings {}
overlap_pragma :: {()}
  : '{-# OVERLAPPABLE' '#-}' {}
  | '{-# OVERLAPPING' '#-}' {}
  | '{-# OVERLAPS' '#-}' {}
  | '{-# INCOHERENT' '#-}' {}
  | {}
deriv_strategy_no_via :: {()}
  : 'stock' {}
  | 'anyclass' {}
  | 'newtype' {}
deriv_strategy_via :: {()}
  : 'via' sigktype {}
deriv_standalone_strategy :: {()}
  : 'stock' {}
  | 'anyclass' {}
  | 'newtype' {}
  | deriv_strategy_via {}
  | {}
opt_class :: {()}
  : {}
  | qtycon {}
opt_injective_info :: {()}
  : {}
  | '|' injectivity_cond {}
injectivity_cond :: {()}
  : tyvarid '->' inj_varids {}
inj_varids :: {()}
  : inj_varids tyvarid {}
  | tyvarid {}
where_type_family :: {()}
  : {}
  | 'where' ty_fam_inst_eqn_list {}
ty_fam_inst_eqn_list :: {()}
  : '{' ty_fam_inst_eqns '}' {}
  | vocurly ty_fam_inst_eqns close {}
  | '{' '..' '}' {}
  | vocurly '..' close {}
ty_fam_inst_eqns :: {()}
  : ty_fam_inst_eqns ';' ty_fam_inst_eqn {}
  | ty_fam_inst_eqns ';' {}
  | ty_fam_inst_eqn {}
  | {}
ty_fam_inst_eqn :: {()}
  : 'forall' tv_bndrs '.' type '=' ktype {}
  | type '=' ktype {}
at_decl_cls :: {()}
  : 'data' opt_family type opt_datafam_kind_sig {}
  | 'type' type opt_at_kind_inj_sig {}
  | 'type' 'family' type opt_at_kind_inj_sig {}
  | 'type' ty_fam_inst_eqn {}
  | 'type' 'instance' ty_fam_inst_eqn {}
opt_family :: {()}
  : {}
  | 'family' {}
opt_instance :: {()}
  : {}
  | 'instance' {}
at_decl_inst :: {()}
  : 'type' opt_instance ty_fam_inst_eqn {}
  | data_or_newtype opt_instance capi_ctype datafam_inst_hdr constrs maybe_derivings {}
  | data_or_newtype opt_instance capi_ctype datafam_inst_hdr opt_kind_sig gadt_constrlist maybe_derivings {}
type_data_or_newtype :: {()}
  : 'data' {}
  | 'newtype' {}
  | 'type' 'data' {}
data_or_newtype :: {()}
  : 'data' {}
  | 'newtype' {}
opt_kind_sig :: {()}
  : {}
  | '::' kind {}
opt_datafam_kind_sig :: {()}
  : {}
  | '::' kind {}
opt_tyfam_kind_sig :: {()}
  : {}
  | '::' kind {}
  | '=' tv_bndr {}
opt_at_kind_inj_sig :: {()}
  : {}
  | '::' kind {}
  | '=' tv_bndr_no_braces '|' injectivity_cond {}
tycl_hdr :: {()}
  : context '=>' type {}
  | type {}
datafam_inst_hdr :: {()}
  : 'forall' tv_bndrs '.' context '=>' type {}
  | 'forall' tv_bndrs '.' type {}
  | context '=>' type {}
  | type {}
capi_ctype :: {()}
  : '{-# CTYPE' STRING STRING '#-}' {}
  | '{-# CTYPE' STRING '#-}' {}
  | {}
stand_alone_deriving :: {()}
  : 'deriving' deriv_standalone_strategy 'instance' maybe_warning_pragma overlap_pragma inst_type {}
role_annot :: {()}
  : 'type' 'role' oqtycon maybe_roles {}
maybe_roles :: {()}
  : {}
  | roles {}
roles :: {()}
  : role {}
  | roles role {}
role :: {()}
  : VARID {}
  | '_' {}
pattern_synonym_decl :: {()}
  : 'pattern' pattern_synonym_lhs '=' pat_syn_pat {}
  | 'pattern' pattern_synonym_lhs '<-' pat_syn_pat {}
  | 'pattern' pattern_synonym_lhs '<-' pat_syn_pat where_decls {}
pattern_synonym_lhs :: {()}
  : con vars0 {}
  | varid conop varid {}
  | con '{' cvars1 '}' {}
vars0 :: {()}
  : {}
  | varid vars0 {}
cvars1 :: {()}
  : var {}
  | var ',' cvars1 {}
where_decls :: {()}
  : 'where' '{' decls '}' {}
  | 'where' vocurly decls close {}
pattern_synonym_sig :: {()}
  : 'pattern' con_list '::' sigtype {}
qvarcon :: {()}
  : qvar {}
  | qcon {}
decl_cls :: {()}
  : at_decl_cls {}
  | decl {}
  | 'default' infixexp '::' sigtype {}
decls_cls :: {()}
  : decls_cls ';' decl_cls {}
  | decls_cls ';' {}
  | decl_cls {}
  | {}
decllist_cls :: {()}
  : '{' decls_cls '}' {}
  | vocurly decls_cls close {}
where_cls :: {()}
  : 'where' decllist_cls {}
  | {}
decl_inst :: {()}
  : at_decl_inst {}
  | decl {}
decls_inst :: {()}
  : decls_inst ';' decl_inst {}
  | decls_inst ';' {}
  | decl_inst {}
  | {}
decllist_inst :: {()}
  : '{' decls_inst '}' {}
  | vocurly decls_inst close {}
where_inst :: {()}
  : 'where' decllist_inst {}
  | {}
decls :: {()}
  : decls ';' decl {}
  | decls ';' {}
  | decl {}
  | {}
decllist :: {()}
  : '{' decls '}' {}
  | vocurly decls close {}
binds :: {()}
  : decllist {}
  | '{' dbinds '}' {}
  | vocurly dbinds close {}
wherebinds :: {()}
  : 'where' binds {}
  | {}
rules :: {()}
  : rules ';' rule {}
  | rules ';' {}
  | rule {}
  | {}
rule :: {()}
  : STRING rule_activation rule_foralls infixexp '=' exp {}
rule_activation :: {()}
  : %shift {}
  | rule_explicit_activation {}
rule_activation_marker :: {()}
  : PREFIX_TILDE {}
  | VARSYM {}
rule_explicit_activation :: {()}
  : '[' INTEGER ']' {}
  | '[' rule_activation_marker INTEGER ']' {}
  | '[' rule_activation_marker ']' {}
rule_foralls :: {()}
  : 'forall' rule_vars '.' 'forall' rule_vars '.' {}
  | 'forall' rule_vars '.' {}
  | %shift {}
rule_vars :: {()}
  : rule_var rule_vars {}
  | {}
rule_var :: {()}
  : varid {}
  | '(' varid '::' ctype ')' {}
maybe_warning_pragma :: {()}
  : '{-# DEPRECATED' strings '#-}' {}
  | '{-# WARNING' warning_category strings '#-}' {}
  | {}
warning_category :: {()}
  : 'in' STRING {}
  | {}
warnings :: {()}
  : warnings ';' warning {}
  | warnings ';' {}
  | warning {}
  | {}
warning :: {()}
  : warning_category namespace_spec namelist strings {}
namespace_spec :: {()}
  : 'type' {}
  | 'data' {}
  | {}
deprecations :: {()}
  : deprecations ';' deprecation {}
  | deprecations ';' {}
  | deprecation {}
  | {}
deprecation :: {()}
  : namespace_spec namelist strings {}
strings :: {()}
  : STRING {}
  | '[' stringlist ']' {}
stringlist :: {()}
  : stringlist ',' STRING {}
  | STRING {}
  | {}
annotation :: {()}
  : '{-# ANN' name_var aexp '#-}' {}
  | '{-# ANN' 'type' otycon aexp '#-}' {}
  | '{-# ANN' 'module' aexp '#-}' {}
fdecl :: {()}
  : 'import' callconv safety fspec {}
  | 'import' callconv fspec {}
  | 'export' callconv fspec {}
callconv :: {()}
  : 'stdcall' {}
  | 'ccall' {}
  | 'capi' {}
  | 'prim' {}
  | 'javascript' {}
safety :: {()}
  : 'unsafe' {}
  | 'safe' {}
  | 'interruptible' {}
fspec :: {()}
  : STRING var '::' sigtype {}
  | STRING_MULTI var '::' sigtype {}
  | var '::' sigtype {}
opt_sig :: {()}
  : {}
  | '::' ctype {}
opt_tyconsig :: {()}
  : {}
  | '::' gtycon {}
sigktype :: {()}
  : sigtype {}
  | ctype '::' kind {}
sigtype :: {()}
  : ctype {}
sig_vars :: {()}
  : sig_vars ',' var {}
  | var {}
sigtypes1 :: {()}
  : sigtype {}
  | sigtype ',' sigtypes1 {}
unpackedness :: {()}
  : '{-# UNPACK' '#-}' {}
  | '{-# NOUNPACK' '#-}' {}
forall_telescope :: {()}
  : 'forall' tv_bndrs '.' {}
  | 'forall' tv_bndrs '->' {}
ktype :: {()}
  : ctype {}
  | ctype '::' kind {}
ctype :: {()}
  : forall_telescope ctype {}
  | context '=>' ctype {}
  | ipvar '::' ctype {}
  | type {}
context :: {()}
  : btype {}
expcontext :: {()}
  : infixexp {}
type :: {()}
  : btype %shift {}
  | btype '->' ctype {}
  | btype mult '->' ctype {}
  | btype '->.' ctype {}
mult :: {()}
  : PREFIX_PERCENT atype {}
expmult :: {()}
  : PREFIX_PERCENT aexp {}
btype :: {()}
  : infixtype {}
infixtype :: {()}
  : ftype %shift {}
  | ftype tyop infixtype {}
  | unpackedness infixtype {}
ftype :: {()}
  : atype {}
  | tyop {}
  | ftype tyarg {}
  | ftype PREFIX_AT atype {}
tyarg :: {()}
  : atype {}
  | unpackedness atype {}
tyop :: {()}
  : qtyconop {}
  | tyvarop {}
  | SIMPLEQUOTE qconop {}
  | SIMPLEQUOTE varop {}
atype :: {()}
  : ntgtycon {}
  | tyvar %shift {}
  | '_' %shift {}
  | '*' {}
  | PREFIX_TILDE atype {}
  | PREFIX_BANG atype {}
  | '{' fielddecls '}' {}
  | '(' ')' {}
  | '(' ktype ',' comma_types1 ')' {}
  | '(#' '#)' {}
  | '(#' comma_types1 '#)' {}
  | '(#' bar_types2 '#)' {}
  | '[' ktype ']' {}
  | '(' ktype ')' {}
  | SIMPLEQUOTE '(' ')' {}
  | SIMPLEQUOTE gen_qcon {}
  | SIMPLEQUOTE sysdcon_nolist {}
  | SIMPLEQUOTE '(' ktype ',' comma_types1 ')' {}
  | '[' ']' {}
  | SIMPLEQUOTE '[' comma_types0 ']' {}
  | SIMPLEQUOTE var {}
  | quasiquote {}
  | splice_untyped {}
  | '[' ktype ',' comma_types1 ']' {}
  | INTEGER {}
  | CHAR {}
  | STRING {}
  | STRING_MULTI {}
  | QVARID {}
inst_type :: {()}
  : sigtype {}
deriv_types :: {()}
  : sigktype {}
  | sigktype ',' deriv_types {}
comma_types0 :: {()}
  : comma_types1 {}
  | {}
comma_types1 :: {()}
  : ktype {}
  | ktype ',' comma_types1 {}
bar_types2 :: {()}
  : ktype '|' ktype {}
  | ktype '|' bar_types2 {}
tv_bndrs :: {()}
  : tv_bndr tv_bndrs {}
  | {}
tv_bndr :: {()}
  : tv_bndr_no_braces {}
  | '{' tyvar '}' {}
  | '{' tyvar '::' kind '}' {}
tv_bndr_no_braces :: {()}
  : tyvar_wc {}
  | '(' tyvar_wc '::' kind ')' {}
tyvar_wc :: {()}
  : tyvar {}
  | '_' {}
fds :: {()}
  : {}
  | '|' fds1 {}
fds1 :: {()}
  : fds1 ',' fd {}
  | fd {}
fd :: {()}
  : varids0 '->' varids0 {}
varids0 :: {()}
  : {}
  | varids0 tyvar {}
kind :: {()}
  : ctype {}
gadt_constrlist :: {()}
  : 'where' '{' gadt_constrs '}' {}
  | 'where' vocurly gadt_constrs close {}
  | {}
gadt_constrs :: {()}
  : gadt_constr ';' gadt_constrs {}
  | gadt_constr {}
  | {}
gadt_constr :: {()}
  : optSemi con_list '::' sigtype {}
constrs :: {()}
  : '=' constrs1 {}
constrs1 :: {()}
  : constrs1 '|' constr {}
  | constr {}
constr :: {()}
  : forall context '=>' constr_stuff {}
  | forall constr_stuff {}
forall :: {()}
  : 'forall' tv_bndrs '.' {}
  | {}
constr_stuff :: {()}
  : infixtype {}
  | '(#' usum_constr '#)' {}
usum_constr :: {()}
  : ktype bars {}
  | bars ktype bars0 {}
fielddecls :: {()}
  : {}
  | fielddecls1 {}
fielddecls1 :: {()}
  : fielddecl ',' fielddecls1 {}
  | fielddecl {}
fielddecl :: {()}
  : sig_vars '::' ctype {}
  | sig_vars PREFIX_PERCENT atype '::' ctype {}
maybe_derivings :: {()}
  : {}
  | derivings {}
derivings :: {()}
  : derivings deriving {}
  | deriving {}
deriving :: {()}
  : 'deriving' deriv_clause_types {}
  | 'deriving' deriv_strategy_no_via deriv_clause_types {}
  | 'deriving' deriv_clause_types deriv_strategy_via {}
deriv_clause_types :: {()}
  : qtycon {}
  | '(' ')' {}
  | '(' deriv_types ')' {}
decl_no_th :: {()}
  : sigdecl {}
  | infixexp opt_sig rhs {}
  | PREFIX_PERCENT atype infixexp opt_sig rhs {}
  | pattern_synonym_decl {}
decl :: {()}
  : decl_no_th {}
  | splice_exp {}
rhs :: {()}
  : '=' exp wherebinds {}
  | gdrhs wherebinds {}
gdrhs :: {()}
  : gdrhs gdrh {}
  | gdrh {}
gdrh :: {()}
  : '|' guardquals '=' exp {}
sigdecl :: {()}
  : infixexp '::' sigtype {}
  | var ',' sig_vars '::' sigtype {}
  | infix prec namespace_spec ops {}
  | pattern_synonym_sig {}
  | '{-# COMPLETE' qcon_list opt_tyconsig '#-}' {}
  | '{-# INLINE' activation qvarcon '#-}' {}
  | '{-# OPAQUE' qvar '#-}' {}
  | '{-# SCC' qvar '#-}' {}
  | '{-# SCC' qvar STRING '#-}' {}
  | '{-# SPECIALISE' activation rule_foralls infixexp sigtypes_maybe '#-}' {}
  | '{-# SPECIALISE_INLINE' activation rule_foralls infixexp sigtypes_maybe '#-}' {}
  | '{-# SPECIALISE' 'instance' inst_type '#-}' {}
  | '{-# MINIMAL' name_boolformula_opt '#-}' {}
sigtypes_maybe :: {()}
  : '::' sigtypes1 {}
  | {}
activation :: {()}
  : %shift {}
  | explicit_activation {}
explicit_activation :: {()}
  : '[' INTEGER ']' {}
  | '[' rule_activation_marker INTEGER ']' {}
quasiquote :: {()}
  : TH_QUASIQUOTE {}
  | TH_QQUASIQUOTE {}
exp :: {()}
  : exp_gen ( infixexp ) {}
exp2 :: {()}
  : exp_gen ( infixexp2 ) {}
exp_gen ( IEXP ) :: {()}
  : IEXP '::' ctype {}
  | IEXP '-<' exp_gen ( IEXP ) {}
  | IEXP '>-' exp_gen ( IEXP ) {}
  | IEXP '-<<' exp_gen ( IEXP ) {}
  | IEXP '>>-' exp_gen ( IEXP ) {}
  | IEXP %shift {}
  | exp_prag ( exp_gen ( IEXP ) ) {}
  | 'type' atype {}
infixexp2 :: {()}
  : infixexp %shift {}
  | infixexp '->' infixexp2 {}
  | infixexp expmult '->' infixexp2 {}
  | infixexp '->.' infixexp2 {}
  | expcontext '=>' infixexp2 {}
  | forall_telescope infixexp2 {}
infixexp :: {()}
  : exp10 {}
  | infixexp qop exp10p {}
exp10p :: {()}
  : exp10 {}
  | exp_prag ( exp10p ) {}
exp_prag ( e ) :: {()}
  : prag_e e {}
exp10 :: {()}
  : '-' fexp %shift {}
  | fexp %shift {}
optSemi :: {()}
  : ';' {}
  | {}
prag_e :: {()}
  : '{-# SCC' STRING '#-}' {}
  | '{-# SCC' VARID '#-}' {}
fexp :: {()}
  : fexp aexp {}
  | fexp PREFIX_AT atype {}
  | 'static' aexp {}
  | aexp {}
aexp :: {()}
  : qvar TIGHT_INFIX_AT aexp {}
  | PREFIX_TILDE aexp {}
  | PREFIX_BANG aexp {}
  | PREFIX_MINUS aexp {}
  | 'let' binds 'in' exp {}
  | '\\' argpats '->' exp {}
  | '\\' 'lcase' altslist ( pats1 ) {}
  | '\\' 'lcases' altslist ( argpats ) {}
  | 'if' exp optSemi 'then' exp optSemi 'else' exp {}
  | 'if' ifgdpats {}
  | 'case' exp 'of' altslist ( pats1 ) {}
  | DO stmtlist {}
  | MDO stmtlist {}
  | 'proc' aexp '->' exp {}
  | aexp1 {}
aexp1 :: {()}
  : aexp1 '{' fbinds '}' {}
  | aexp1 TIGHT_INFIX_PROJ field {}
  | aexp2 {}
aexp2 :: {()}
  : qvar {}
  | qcon {}
  | ipvar %shift {}
  | overloaded_label {}
  | literal {}
  | INTEGER {}
  | RATIONAL {}
  | '(' texp ')' {}
  | '(' tup_exprs ')' {}
  | '(' orpats ( exp2 ) ')' {}
  | '(' projection ')' {}
  | '(#' texp '#)' {}
  | '(#' tup_exprs '#)' {}
  | '[' list ']' {}
  | '_' {}
  | splice_untyped {}
  | splice_typed {}
  | SIMPLEQUOTE qvar {}
  | SIMPLEQUOTE qcon {}
  | TH_TY_QUOTE tyvar {}
  | TH_TY_QUOTE gtycon {}
  | TH_TY_QUOTE %shift {}
  | '[|' exp '|]' {}
  | '[||' exp '||]' {}
  | '[t|' ktype '|]' {}
  | '[p|' infixexp '|]' {}
  | '[d|' cvtopbody '|]' {}
  | quasiquote {}
  | '(|' aexp cmdargs '|)' {}
projection :: {()}
  : projection TIGHT_INFIX_PROJ field {}
  | PREFIX_PROJ field {}
splice_exp :: {()}
  : splice_untyped {}
  | splice_typed {}
splice_untyped :: {()}
  : PREFIX_DOLLAR aexp2 {}
splice_typed :: {()}
  : PREFIX_DOLLAR_DOLLAR aexp2 {}
cmdargs :: {()}
  : cmdargs acmd {}
  | {}
acmd :: {()}
  : aexp {}
cvtopbody :: {()}
  : '{' cvtopdecls0 '}' {}
  | vocurly cvtopdecls0 close {}
cvtopdecls0 :: {()}
  : topdecls_semi {}
  | topdecls {}
texp :: {()}
  : exp2 {}
  | infixexp qop {}
  | qopm infixexp {}
orpats ( EXP ) :: {()}
  : EXP %shift {}
  | EXP ';' orpats ( EXP ) {}
tup_exprs :: {()}
  : texp commas_tup_tail {}
  | commas tup_tail {}
  | texp bars {}
  | bars texp bars0 {}
commas_tup_tail :: {()}
  : commas tup_tail {}
tup_tail :: {()}
  : texp commas_tup_tail {}
  | texp {}
  | %shift {}
list :: {()}
  : texp {}
  | lexps {}
  | texp '..' {}
  | texp ',' exp2 '..' {}
  | texp '..' exp2 {}
  | texp ',' exp2 '..' exp2 {}
  | texp '|' flattenedpquals {}
lexps :: {()}
  : lexps ',' texp {}
  | texp ',' texp {}
flattenedpquals :: {()}
  : pquals {}
pquals :: {()}
  : squals '|' pquals {}
  | squals {}
squals :: {()}
  : squals ',' transformqual {}
  | squals ',' qual {}
  | transformqual {}
  | qual {}
transformqual :: {()}
  : 'then' exp {}
  | 'then' exp 'by' exp {}
  | 'then' 'group' 'using' exp {}
  | 'then' 'group' 'by' exp 'using' exp {}
guardquals :: {()}
  : guardquals1 {}
guardquals1 :: {()}
  : guardquals1 ',' qual {}
  | qual {}
altslist ( PATS ) :: {()}
  : '{' alts ( PATS ) '}' {}
  | vocurly alts ( PATS ) close {}
  | '{' '}' {}
  | vocurly close {}
alts ( PATS ) :: {()}
  : alts1 ( PATS ) {}
  | ';' alts ( PATS ) {}
alts1 ( PATS ) :: {()}
  : alts1 ( PATS ) ';' alt ( PATS ) {}
  | alts1 ( PATS ) ';' {}
  | alt ( PATS ) {}
alt ( PATS ) :: {()}
  : PATS alt_rhs {}
alt_rhs :: {()}
  : ralt wherebinds {}
ralt :: {()}
  : '->' exp {}
  | gdpats {}
gdpats :: {()}
  : gdpats gdpat {}
  | gdpat {}
ifgdpats :: {()}
  : '{' gdpats '}' {}
  | gdpats close {}
gdpat :: {()}
  : '|' guardquals '->' exp {}
pat_syn_pat :: {()}
  : exp {}
pat :: {()}
  : orpats ( exp ) {}
pats1 :: {()}
  : pat {}
bindpat :: {()}
  : exp {}
argpat :: {()}
  : apat {}
  | PREFIX_AT atype {}
argpats :: {()}
  : argpat argpats {}
  | {}
apat :: {()}
  : aexp {}
stmtlist :: {()}
  : '{' stmts '}' {}
  | vocurly stmts close {}
stmts :: {()}
  : stmts ';' stmt {}
  | stmts ';' {}
  | stmt {}
  | {}
maybe_stmt :: {()}
  : stmt {}
  | {}
e_stmt :: {()}
  : stmt {}
stmt :: {()}
  : qual {}
  | 'rec' stmtlist {}
qual :: {()}
  : bindpat '<-' exp {}
  | exp {}
  | 'let' binds {}
fbinds :: {()}
  : fbinds1 {}
  | {}
fbinds1 :: {()}
  : fbind ',' fbinds1 {}
  | fbind {}
  | '..' {}
fbind :: {()}
  : qvar '=' texp {}
  | qvar {}
  | field TIGHT_INFIX_PROJ fieldToUpdate '=' texp {}
  | field TIGHT_INFIX_PROJ fieldToUpdate {}
fieldToUpdate :: {()}
  : fieldToUpdate TIGHT_INFIX_PROJ field {}
  | field {}
dbinds :: {()}
  : dbinds ';' dbind {}
  | dbinds ';' {}
  | dbind {}
dbind :: {()}
  : ipvar '=' exp {}
ipvar :: {()}
  : IPDUPVARID {}
overloaded_label :: {()}
  : LABELVARID {}
name_boolformula_opt :: {()}
  : name_boolformula {}
  | {}
name_boolformula :: {()}
  : name_boolformula_and {}
  | name_boolformula_and '|' name_boolformula {}
name_boolformula_and :: {()}
  : name_boolformula_and_list {}
name_boolformula_and_list :: {()}
  : name_boolformula_atom {}
  | name_boolformula_atom ',' name_boolformula_and_list {}
name_boolformula_atom :: {()}
  : '(' name_boolformula ')' {}
  | name_var {}
namelist :: {()}
  : name_var {}
  | name_var ',' namelist {}
name_var :: {()}
  : var {}
  | con {}
qcon :: {()}
  : gen_qcon {}
  | syscon {}
gen_qcon :: {()}
  : qconid {}
  | '(' qconsym ')' {}
con :: {()}
  : conid {}
  | '(' consym ')' {}
  | syscon {}
con_list :: {()}
  : con {}
  | con ',' con_list {}
qcon_list :: {()}
  : qcon {}
  | qcon ',' qcon_list {}
sysdcon_nolist :: {()}
  : '(' commas ')' {}
  | '(#' '#)' {}
  | '(#' commas '#)' {}
syscon :: {()}
  : sysdcon {}
  | '(' '->' ')' {}
sysdcon :: {()}
  : sysdcon_nolist {}
  | '(' ')' {}
  | '[' ']' {}
conop :: {()}
  : consym {}
  | '`' conid '`' {}
qconop :: {()}
  : qconsym {}
  | '`' qconid '`' {}
gtycon :: {()}
  : ntgtycon {}
  | '(' ')' {}
  | '(#' '#)' {}
  | '[' ']' {}
ntgtycon :: {()}
  : oqtycon {}
  | '(' commas ')' {}
  | '(#' commas '#)' {}
  | '(#' bars '#)' {}
  | '(' '->' ')' {}
oqtycon :: {()}
  : qtycon {}
  | '(' qtyconsym ')' {}
oqtycon_no_varcon :: {()}
  : qtycon {}
  | '(' QCONSYM ')' {}
  | '(' CONSYM ')' {}
  | '(' ':' ')' {}
qtyconop :: {()}
  : qtyconsym %shift {}
  | '`' qtycon '`' {}
qtycon :: {()}
  : QCONID {}
  | tycon {}
tycon :: {()}
  : CONID {}
qtyconsym :: {()}
  : QCONSYM {}
  | QVARSYM {}
  | tyconsym {}
tyconsym :: {()}
  : CONSYM {}
  | VARSYM {}
  | ':' {}
  | '-' {}
  | '.' {}
otycon :: {()}
  : tycon {}
  | '(' tyconsym ')' {}
op :: {()}
  : varop {}
  | conop {}
  | '->' {}
varop :: {()}
  : varsym {}
  | '`' varid '`' {}
qop :: {()}
  : qvarop {}
  | qconop {}
  | hole_op {}
qopm :: {()}
  : qvaropm {}
  | qconop {}
  | hole_op {}
hole_op :: {()}
  : '`' '_' '`' {}
qvarop :: {()}
  : qvarsym {}
  | '`' qvarid '`' {}
qvaropm :: {()}
  : qvarsym_no_minus {}
  | '`' qvarid '`' {}
tyvar :: {()}
  : tyvarid {}
tyvarop :: {()}
  : '`' tyvarid '`' {}
tyvarid :: {()}
  : VARID {}
  | special_id {}
  | 'unsafe' {}
  | 'safe' {}
  | 'interruptible' {}
var :: {()}
  : varid {}
  | '(' varsym ')' {}
qvar :: {()}
  : qvarid {}
  | '(' varsym ')' {}
  | '(' qvarsym1 ')' {}
field :: {()}
  : varid {}
qvarid :: {()}
  : varid {}
  | QVARID {}
varid :: {()}
  : VARID {}
  | special_id {}
  | 'unsafe' {}
  | 'safe' {}
  | 'interruptible' {}
  | 'family' {}
  | 'role' {}
qvarsym :: {()}
  : varsym {}
  | qvarsym1 {}
qvarsym_no_minus :: {()}
  : varsym_no_minus {}
  | qvarsym1 {}
qvarsym1 :: {()}
  : QVARSYM {}
varsym :: {()}
  : varsym_no_minus {}
  | '-' {}
varsym_no_minus :: {()}
  : VARSYM {}
  | special_sym {}
special_id :: {()}
  : 'as' {}
  | 'qualified' {}
  | 'hiding' {}
  | 'export' {}
  | 'label' {}
  | 'dynamic' {}
  | 'stdcall' {}
  | 'ccall' {}
  | 'capi' {}
  | 'prim' {}
  | 'javascript' {}
  | 'group' %shift {}
  | 'stock' {}
  | 'anyclass' {}
  | 'via' {}
  | 'unit' {}
  | 'dependency' {}
  | 'signature' {}
  | 'quote' {}
  | 'splice' {}
special_sym :: {()}
  : '.' {}
  | '*' {}
qconid :: {()}
  : conid {}
  | QCONID {}
conid :: {()}
  : CONID {}
qconsym :: {()}
  : consym {}
  | QCONSYM {}
consym :: {()}
  : CONSYM {}
  | ':' {}
literal :: {()}
  : CHAR {}
  | STRING {}
  | STRING_MULTI {}
  | PRIMINTEGER {}
  | PRIMWORD {}
  | PRIMINTEGER8 {}
  | PRIMINTEGER16 {}
  | PRIMINTEGER32 {}
  | PRIMINTEGER64 {}
  | PRIMWORD8 {}
  | PRIMWORD16 {}
  | PRIMWORD32 {}
  | PRIMWORD64 {}
  | PRIMCHAR {}
  | PRIMSTRING {}
  | PRIMFLOAT {}
  | PRIMDOUBLE {}
close :: {()}
  : vccurly {}
  | error {}
modid :: {()}
  : CONID {}
  | QCONID {}
commas :: {()}
  : commas ',' {}
  | ',' {}
bars0 :: {()}
  : bars {}
  | {}
bars :: {()}
  : bars '|' {}
  | '|' {}
