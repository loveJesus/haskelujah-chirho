// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Writes a parsed module as `reference-chirho/ParsedTreesChirho.hs` writes GHC's: a node
//! to a line, indented by its depth. It reads the text that `{:?}` makes of our tree, so
//! what the tree holds is compared, all of it, with no second description of the tree to
//! keep; where our tree says the same thing in another shape, `node_chirho` has a rule.

use std::fmt::{Debug, Write};

/// A part of the debug text.
#[derive(Clone)]
enum PartChirho<'t> {
    /// `()`, and what has nothing else in it.
    SilentChirho,
    AtomChirho(String),
    ListChirho(Vec<PartChirho<'t>>),
    TupleChirho(Vec<PartChirho<'t>>),
    PlacedChirho(u32, u32, Box<PartChirho<'t>>),
    NodeChirho(&'t str, Vec<PartChirho<'t>>),
}

use PartChirho::{AtomChirho, ListChirho, NodeChirho, PlacedChirho, SilentChirho, TupleChirho};

impl<'t> PartChirho<'t> {
    fn insert_chirho(&mut self, at_chirho: usize, new_chirho: PartChirho<'t>) {
        match self {
            PlacedChirho(_, _, inner_chirho) => inner_chirho.insert_chirho(at_chirho, new_chirho),
            NodeChirho(_, parts_chirho) => parts_chirho.insert(at_chirho, new_chirho),
            _ => {}
        }
    }
}

/// The shape of a tree. With the source, the nodes have their places, in characters.
pub fn shape_chirho(tree_chirho: &impl Debug, source_chirho: Option<&str>) -> String {
    let debug_chirho = format!("{tree_chirho:?}");
    let mut reader_chirho = ReaderChirho {
        text_chirho: &debug_chirho,
        at_chirho: 0,
    };
    let root_chirho = reader_chirho.part_chirho();
    let mut writer_chirho = WriterChirho {
        out_chirho: String::with_capacity(debug_chirho.len() / 4),
        characters_chirho: source_chirho.map(characters_before_chirho),
    };
    writer_chirho.part_chirho(0, "", root_chirho);
    writer_chirho.out_chirho
}

/// For each byte of the source, how many characters begin before it.
pub fn characters_before_chirho(source_chirho: &str) -> Vec<u32> {
    let mut count_chirho = 0;
    let mut before_chirho = Vec::with_capacity(source_chirho.len() + 1);
    for byte_chirho in source_chirho.bytes() {
        before_chirho.push(count_chirho);
        if byte_chirho & 0xC0 != 0x80 {
            count_chirho += 1;
        }
    }
    before_chirho.push(count_chirho);
    before_chirho
}

struct ReaderChirho<'t> {
    text_chirho: &'t str,
    at_chirho: usize,
}

impl<'t> ReaderChirho<'t> {
    fn rest_chirho(&self) -> &'t str {
        &self.text_chirho[self.at_chirho..]
    }

    fn peek_chirho(&self) -> u8 {
        self.text_chirho
            .as_bytes()
            .get(self.at_chirho)
            .copied()
            .unwrap_or(0)
    }

    fn eat_chirho(&mut self, word_chirho: &str) -> bool {
        let found_chirho = self.rest_chirho().starts_with(word_chirho);
        if found_chirho {
            self.at_chirho += word_chirho.len();
        }
        found_chirho
    }

    fn expect_chirho(&mut self, word_chirho: &str) {
        assert!(
            self.eat_chirho(word_chirho),
            "`{word_chirho}` expected before {:.80}",
            self.rest_chirho()
        );
    }

    fn items_chirho(&mut self, end_chirho: &str) -> Vec<PartChirho<'t>> {
        let mut items_chirho = Vec::new();
        while !self.eat_chirho(end_chirho) {
            if !items_chirho.is_empty() {
                self.expect_chirho(", ");
                if self.eat_chirho(end_chirho) {
                    break;
                }
            }
            items_chirho.push(self.part_chirho());
        }
        items_chirho
    }

    fn part_chirho(&mut self) -> PartChirho<'t> {
        match self.peek_chirho() {
            b'(' => {
                self.at_chirho += 1;
                let mut items_chirho = self.items_chirho(")");
                match items_chirho.len() {
                    0 => SilentChirho,
                    1 => items_chirho.remove(0),
                    _ => TupleChirho(items_chirho),
                }
            }
            b'[' => {
                self.at_chirho += 1;
                ListChirho(self.items_chirho("]"))
            }
            b'"' => AtomChirho(self.text_literal_chirho()),
            _ => self.word_chirho(),
        }
    }

    fn text_literal_chirho(&mut self) -> String {
        self.at_chirho += 1;
        let mut text_chirho = String::new();
        let mut characters_chirho = self.rest_chirho().char_indices();
        while let Some((index_chirho, character_chirho)) = characters_chirho.next() {
            match character_chirho {
                '"' => {
                    self.at_chirho += index_chirho + 1;
                    break;
                }
                '\\' => match characters_chirho.next().map(|found_chirho| found_chirho.1) {
                    Some('n') => text_chirho.push('\n'),
                    Some('t') => text_chirho.push('\t'),
                    Some('r') => text_chirho.push('\r'),
                    Some('0') => text_chirho.push('\0'),
                    Some('u') => {
                        let digits_chirho: String = characters_chirho
                            .by_ref()
                            .map(|found_chirho| found_chirho.1)
                            .skip(1)
                            .take_while(|digit_chirho| *digit_chirho != '}')
                            .collect();
                        let code_chirho = u32::from_str_radix(&digits_chirho, 16).unwrap();
                        text_chirho.push(char::from_u32(code_chirho).unwrap());
                    }
                    Some(plain_chirho) => text_chirho.push(plain_chirho),
                    None => break,
                },
                plain_chirho => text_chirho.push(plain_chirho),
            }
        }
        quoted_chirho(text_chirho.chars().map(u32::from))
    }

    /// A number, a constructor with what it holds, or a name of the program that was read.
    fn word_chirho(&mut self) -> PartChirho<'t> {
        let rest_chirho = self.rest_chirho();
        let end_chirho = rest_chirho
            .find([' ', ',', '(', ')', '[', ']', '{', '}'])
            .unwrap_or(rest_chirho.len());
        let word_chirho = &rest_chirho[..end_chirho];
        // `Some{d}` is a constructor of the program that was read.
        if rest_chirho[end_chirho..].starts_with('{') {
            return self.name_chirho();
        }
        self.at_chirho += end_chirho;
        if word_chirho == "Span" {
            return self.span_chirho();
        }
        if let Some(name_chirho) = word_chirho.strip_suffix("Chirho") {
            let fields_chirho = if self.eat_chirho(" { ") {
                self.fields_chirho()
            } else if self.eat_chirho("(") {
                self.items_chirho(")")
            } else {
                Vec::new()
            };
            return constructor_chirho(name_chirho, fields_chirho);
        }
        match word_chirho {
            "None" => return NodeChirho("Nothing", Vec::new()),
            "Some" => {
                self.expect_chirho("(");
                return NodeChirho("Just", self.items_chirho(")"));
            }
            "Orig" | "Exact" => {
                self.expect_chirho("(");
                let AtomChirho(name_chirho) = self.name_chirho() else {
                    unreachable!("a name is an atom")
                };
                self.expect_chirho(")");
                // The unit of an `Orig` is not in GHC's half of the comparison.
                let name_chirho = name_chirho
                    .split_once(':')
                    .filter(|_| word_chirho == "Orig")
                    .map_or(name_chirho.as_str(), |parts_chirho| parts_chirho.1);
                return AtomChirho(format!("Exact({name_chirho})"));
            }
            "true" => return NodeChirho("True", Vec::new()),
            "false" => return NodeChirho("False", Vec::new()),
            _ => {}
        }
        self.at_chirho -= end_chirho;
        self.name_chirho()
    }

    /// `Span(FileIdChirho(0), 28..303)`, after the word.
    fn span_chirho(&mut self) -> PartChirho<'t> {
        let rest_chirho = self.rest_chirho();
        let from_chirho = rest_chirho.find(", ").expect("a span has a file") + 2;
        let to_chirho = from_chirho
            + rest_chirho[from_chirho..]
                .find(')')
                .expect("a span has an end");
        self.at_chirho += to_chirho + 1;
        let (start_chirho, end_chirho) = rest_chirho[from_chirho..to_chirho]
            .split_once("..")
            .expect("a span is a range");
        PlacedChirho(
            start_chirho.parse().expect("a span begins at a number"),
            end_chirho.parse().expect("a span ends at a number"),
            Box::new(SilentChirho),
        )
    }

    /// `x{v}`, `M.x{v}`, `GHC.Internal.Tuple.(,){d}`; `M` alone; or a number.
    fn name_chirho(&mut self) -> PartChirho<'t> {
        let rest_chirho = self.rest_chirho();
        let end_chirho = rest_chirho
            .find([' ', ',', '(', ')', '[', ']', '{', '}'])
            .unwrap_or(rest_chirho.len());
        let brackets_chirho = end_chirho == 0 || rest_chirho[..end_chirho].ends_with('.');
        let named_chirho = brackets_chirho || rest_chirho[end_chirho..].starts_with('{');
        let end_chirho = if named_chirho {
            rest_chirho
                .find('}')
                .map_or(rest_chirho.len(), |at_chirho| at_chirho + 1)
        } else {
            end_chirho
        };
        self.at_chirho += end_chirho;
        AtomChirho(rest_chirho[..end_chirho].to_owned())
    }

    fn fields_chirho(&mut self) -> Vec<PartChirho<'t>> {
        let mut fields_chirho = Vec::new();
        while !self.eat_chirho(" }") {
            if !fields_chirho.is_empty() {
                self.expect_chirho(", ");
            }
            let rest_chirho = self.rest_chirho();
            let colon_chirho = rest_chirho.find(": ").expect("a field has a name");
            self.at_chirho += colon_chirho + 2;
            fields_chirho.push(self.part_chirho());
        }
        fields_chirho
    }
}

/// The characters of a literal, those outside printable ASCII by their numbers.
fn quoted_chirho(codes_chirho: impl Iterator<Item = u32>) -> String {
    let mut out_chirho = String::from('"');
    for code_chirho in codes_chirho {
        match code_chirho {
            0x22 | 0x5C | 0..=0x1F | 0x7F.. => {
                let _ = write!(out_chirho, "\\{code_chirho};");
            }
            _ => out_chirho.extend(char::from_u32(code_chirho)),
        }
    }
    out_chirho.push('"');
    out_chirho
}

/// A constructor of ours under its own name, with places read out.
fn constructor_chirho<'t>(
    name_chirho: &'t str,
    mut parts_chirho: Vec<PartChirho<'t>>,
) -> PartChirho<'t> {
    if name_chirho != "L" {
        return NodeChirho(name_chirho, parts_chirho);
    }
    let node_chirho = parts_chirho.remove(1);
    let PlacedChirho(start_chirho, end_chirho, _) = parts_chirho.remove(0) else {
        unreachable!("a located node begins with its place")
    };
    // Only the roles of an annotation are options with places; this is a module's name.
    let node_chirho = match node_chirho {
        NodeChirho("Nothing", _) => AtomChirho("None".to_owned()),
        node_chirho => node_chirho,
    };
    PlacedChirho(start_chirho, end_chirho, Box::new(node_chirho))
}

struct WriterChirho {
    out_chirho: String,
    characters_chirho: Option<Vec<u32>>,
}

impl WriterChirho {
    fn line_chirho(&mut self, depth_chirho: usize, head_chirho: &str, place_chirho: &str) {
        for _ in 0..depth_chirho % 100 {
            self.out_chirho.push(' ');
        }
        self.out_chirho.push_str(head_chirho);
        self.out_chirho.push_str(place_chirho);
        self.out_chirho.push('\n');
    }

    fn part_chirho(
        &mut self,
        depth_chirho: usize,
        place_chirho: &str,
        part_chirho: PartChirho<'_>,
    ) {
        match part_chirho {
            SilentChirho => {}
            AtomChirho(text_chirho) => self.line_chirho(depth_chirho, &text_chirho, place_chirho),
            ListChirho(items_chirho) => {
                self.line_chirho(
                    depth_chirho,
                    &format!("[{}]", items_chirho.len()),
                    place_chirho,
                );
                self.parts_chirho(depth_chirho + 1, items_chirho);
            }
            // Part of the node that holds it, as in GHC's extension fields.
            TupleChirho(items_chirho) => self.parts_chirho(depth_chirho, items_chirho),
            PlacedChirho(start_chirho, end_chirho, node_chirho) => {
                let place_chirho = self.place_chirho(start_chirho, end_chirho);
                self.part_chirho(depth_chirho, &place_chirho, *node_chirho);
            }
            NodeChirho(name_chirho, parts_chirho) => {
                self.node_chirho(depth_chirho, place_chirho, name_chirho, parts_chirho);
            }
        }
    }

    fn parts_chirho(&mut self, depth_chirho: usize, parts_chirho: Vec<PartChirho<'_>>) {
        for part_chirho in parts_chirho {
            self.part_chirho(depth_chirho, "", part_chirho);
        }
    }

    fn place_chirho(&self, start_chirho: u32, end_chirho: u32) -> String {
        match &self.characters_chirho {
            None => String::new(),
            Some(_) if (start_chirho, end_chirho) == (0, 0) => " @?".to_owned(),
            Some(characters_chirho) => format!(
                " @{}-{}",
                characters_chirho[start_chirho as usize], characters_chirho[end_chirho as usize]
            ),
        }
    }

    /// A node of ours; where GHC says it in another shape, in that shape.
    fn node_chirho(
        &mut self,
        depth_chirho: usize,
        place_chirho: &str,
        name_chirho: &str,
        mut parts_chirho: Vec<PartChirho<'_>>,
    ) {
        // `X(XDecl { .. })`, where GHC's constructor has the fields itself.
        if matches!(name_chirho, "ClassDecl")
            && let Some(NodeChirho(_, fields_chirho)) = parts_chirho.pop()
        {
            parts_chirho = fields_chirho;
            wrap_items_chirho(&mut parts_chirho[9], "TyFamInstDecl");
        }
        // A type between the two that GHC has and our tree does without.
        let between_chirho = match name_chirho {
            "WarningD" => "Warnings",
            "RuleD" => "HsRules",
            "TyFamInstD" => "TyFamInstDecl",
            "DataFamInstD" => "DataFamInstDecl",
            "ViaStrategy" => "XViaStrategyPs",
            "HsTypedSplice" => "HsTypedSpliceExpr",
            "HsIPBinds" => "IPBinds",
            _ => "",
        };
        if !between_chirho.is_empty() {
            parts_chirho = vec![NodeChirho(between_chirho, parts_chirho)];
        }
        // Where the variables of a signature are is not in our tree, but for a constructor's.
        let place_chirho = match name_chirho {
            "HsOuterExplicit" | "HsOuterImplicit" => "",
            _ => place_chirho,
        };
        let name_chirho = match name_chirho {
            // Types whose one constructor GHC names otherwise.
            "LHsQTyVars" => "HsQTvs",
            "HsConDeclField" => "CDF",
            "HsSigType" => "HsSig",
            "HsWildCardBndrs" => "HsWC",
            "HsPatSigType" => "HsPS",
            "HsTyPat" => "HsTP",
            "MatchGroup" => "MG",
            "IntegralLit" => "IL",
            "RuleDecl" => "HsRule",
            "WarnDecl" => "Warning",
            "AnnDecl" => "HsAnnotation",
            "HsBang" => "HsSrcBang",
            // Constructors.
            "Specified" => "SpecifiedSpec",
            "Inferred" => "InferredSpec",
            "NormalLevel" => "NotLevelled",
            "QuoteLevel" => "ImportDeclQuote",
            "SpliceLevel" => "ImportDeclSplice",
            "CCall" => "CCallConv",
            "CApi" => "CApiConv",
            "StdCall" => "StdCallConv",
            "PrimCall" => "PrimCallConv",
            "JavaScriptCall" => "JavaScriptCallConv",
            // The same in another arrangement.
            "HsTyVarBndr" => {
                rename_option_chirho(&mut parts_chirho[2], "HsBndrNoKind", "HsBndrKind");
                "HsTvb"
            }
            "ExplicitTuple" => {
                if let ListChirho(items_chirho) = &mut parts_chirho[0] {
                    for item_chirho in items_chirho {
                        rename_option_chirho(item_chirho, "Missing", "Present");
                    }
                }
                name_chirho
            }
            "HsModule" => {
                let deprecation_chirho = parts_chirho.remove(1);
                parts_chirho.insert(0, NodeChirho("XModulePs", vec![deprecation_chirho]));
                name_chirho
            }
            "ImportDecl" => {
                rename_option_chirho(&mut parts_chirho[2], "NoRawPkgQual", "RawPkgQual");
                let implicit_chirho = parts_chirho.remove(0);
                parts_chirho.insert(0, NodeChirho("XImportDeclPass", vec![implicit_chirho]));
                name_chirho
            }
            "IEThingWith" => {
                rename_option_chirho(&mut parts_chirho[2], "NoIEWildcard", "IEWildcard");
                name_chirho
            }
            // The functions of rebindable syntax, which no parsed tree has.
            "BindStmt" => {
                parts_chirho.pop();
                name_chirho
            }
            // For how many arguments a function is inlined: no source says it.
            "InlinePragma" => {
                parts_chirho.insert(1, NodeChirho("Nothing", Vec::new()));
                name_chirho
            }
            // GHC does not say where the fields of a selector are.
            "HsProjection" => {
                if let ListChirho(fields_chirho) = &mut parts_chirho[0] {
                    for field_chirho in fields_chirho {
                        if let PlacedChirho(_, _, inner_chirho) = field_chirho {
                            *field_chirho = (**inner_chirho).clone();
                        }
                    }
                }
                name_chirho
            }
            "RoleAnnotDecl" => {
                if let ListChirho(roles_chirho) = &mut parts_chirho[1] {
                    for role_chirho in roles_chirho {
                        if let PlacedChirho(_, _, inner_chirho) = role_chirho
                            && matches!(&**inner_chirho, AtomChirho(_))
                        {
                            **inner_chirho = NodeChirho("Nothing", Vec::new());
                        }
                    }
                }
                name_chirho
            }
            "CType" => {
                wrap_items_chirho(&mut parts_chirho[0], "Header");
                name_chirho
            }
            "CFunction" => {
                parts_chirho.insert(1, NodeChirho("Nothing", Vec::new()));
                parts_chirho = vec![NodeChirho("StaticTarget", parts_chirho)];
                name_chirho
            }
            "Dynamic" => {
                parts_chirho = vec![NodeChirho("DynamicTarget", parts_chirho)];
                "CFunction"
            }
            // The literal is there twice, for the comparison and for the subtraction.
            "NPlusKPat" => {
                wrap_chirho(&mut parts_chirho[1], "HsIntegral");
                let literal_chirho = match &parts_chirho[1] {
                    PlacedChirho(_, _, literal_chirho) => (**literal_chirho).clone(),
                    literal_chirho => literal_chirho.clone(),
                };
                parts_chirho.insert(2, literal_chirho);
                name_chirho
            }
            "PatSynBind" if parts_chirho.len() > 1 => "PSB",
            "ClsInstDecl" => {
                wrap_items_chirho(&mut parts_chirho[4], "TyFamInstDecl");
                wrap_items_chirho(&mut parts_chirho[5], "DataFamInstDecl");
                name_chirho
            }
            "HsRecFields" => {
                wrap_items_chirho(&mut parts_chirho[1], "RecFieldsDotDot");
                name_chirho
            }
            "HsPragSCC" if parts_chirho.len() > 1 => {
                wrap_chirho(&mut parts_chirho[0], "HsPragSCC");
                "HsPragE"
            }
            "ForeignExport" => {
                let entity_chirho = parts_chirho.pop().expect("an export has an entity");
                let convention_chirho = parts_chirho.pop().expect("and a convention");
                let mut static_chirho = convention_chirho;
                wrap_chirho(&mut static_chirho, "CExportStatic");
                static_chirho.insert_chirho(0, entity_chirho);
                parts_chirho.push(NodeChirho("CExport", vec![static_chirho]));
                name_chirho
            }
            "ForeignImport" => {
                let mut import_chirho = parts_chirho.split_off(2);
                wrap_items_chirho(&mut import_chirho[2], "Header");
                parts_chirho.push(NodeChirho("CImport", import_chirho));
                name_chirho
            }
            "HsChar" | "HsCharPrim" | "HsCharTy" => {
                if let AtomChirho(code_chirho) = &mut parts_chirho[0] {
                    let character_chirho = code_chirho.parse().expect("a character is a number");
                    *code_chirho = quoted_chirho(std::iter::once(character_chirho));
                }
                name_chirho
            }
            "HsStringPrim" => {
                if let ListChirho(bytes_chirho) = &parts_chirho[0] {
                    let codes_chirho = bytes_chirho.iter().map(|byte_chirho| match byte_chirho {
                        AtomChirho(code_chirho) => code_chirho.parse().expect("a byte is a number"),
                        _ => unreachable!("bytes are numbers"),
                    });
                    parts_chirho = vec![AtomChirho(quoted_chirho(codes_chirho))];
                }
                name_chirho
            }
            "FractionalLit" => {
                let text_chirho = fraction_chirho(&parts_chirho);
                self.line_chirho(depth_chirho, &text_chirho, place_chirho);
                return;
            }
            "HsIntegral" | "HsFractional" | "HsIsString" => {
                self.line_chirho(depth_chirho, "OverLit", place_chirho);
                self.line_chirho(depth_chirho + 1, name_chirho, "");
                self.parts_chirho(depth_chirho + 2, parts_chirho);
                return;
            }
            _ => name_chirho,
        };
        self.line_chirho(depth_chirho, name_chirho, place_chirho);
        self.parts_chirho(depth_chirho + 1, parts_chirho);
    }
}

/// Puts a constructor around a part, inside its place.
fn wrap_chirho(part_chirho: &mut PartChirho<'_>, name_chirho: &'static str) {
    if let PlacedChirho(_, _, inner_chirho) = part_chirho {
        wrap_chirho(inner_chirho, name_chirho);
    } else {
        let inner_chirho = std::mem::replace(part_chirho, SilentChirho);
        *part_chirho = NodeChirho(name_chirho, vec![inner_chirho]);
    }
}

/// Puts a constructor around each item of a list, or what an `Option` has.
fn wrap_items_chirho(part_chirho: &mut PartChirho<'_>, name_chirho: &'static str) {
    if let ListChirho(items_chirho) | NodeChirho("Just", items_chirho) = part_chirho {
        for item_chirho in items_chirho {
            wrap_chirho(item_chirho, name_chirho);
        }
    }
}

/// An `Option` for which GHC has a type of its own.
fn rename_option_chirho(
    part_chirho: &mut PartChirho<'_>,
    nothing_chirho: &'static str,
    just_chirho: &'static str,
) {
    if let NodeChirho(name_chirho, _) = part_chirho {
        match *name_chirho {
            "Nothing" => *name_chirho = nothing_chirho,
            "Just" => *name_chirho = just_chirho,
            _ => {}
        }
    }
}

/// `1.5e3` is `15 / 1` times ten to the second in GHC's tree.
fn fraction_chirho(parts_chirho: &[PartChirho<'_>]) -> String {
    let word_chirho = |index_chirho: usize| match &parts_chirho[index_chirho] {
        AtomChirho(text_chirho) => text_chirho.as_str(),
        NodeChirho(name_chirho, _) => name_chirho,
        _ => "",
    };
    let (step_chirho, base_chirho) = match word_chirho(4) {
        "Two" => (4, "Base2"),
        _ => (1, "Base10"),
    };
    let number_chirho =
        |text_chirho: &str| -> i128 { text_chirho.parse().expect("an exponent of ordinary size") };
    format!(
        "FL {} {}/1 {} {base_chirho}",
        word_chirho(0),
        word_chirho(1),
        number_chirho(word_chirho(3)) - number_chirho(word_chirho(2)) * step_chirho
    )
}
