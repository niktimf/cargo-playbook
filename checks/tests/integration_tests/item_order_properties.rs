//! Properties of the item-order rule over generated files.
//!
//! A generated file declares types, some with an `impl`, then free
//! functions, and each of them uses only types and functions declared
//! above it. The bodies also name declarations where the rule does not
//! count a use: comments, doc comments, strings, `use` declarations,
//! method calls, fields, paths through another type and calls from an
//! `impl`. Half of the files end with the test module and a function
//! below it. Such a file passes. With one used declaration moved below
//! the others, the file gets one finding, and the generator knows the
//! line of the moved name and the line of its first use.

use cargo_playbook_checks::{Limits, Rule};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::{Index, select};

use crate::check_one;

/// The most types and the most functions in a generated file.
const MAX_DECLARATIONS: usize = 4;
/// The most lines in a body, and the most `use` declarations at the top
/// of a file.
const MAX_LINES: usize = 3;
/// The test module, with a function above the one it calls, and a
/// function below the module that functions above it may call: the rule
/// reads neither.
const TESTS: &str = "#[cfg(test)]
mod tests {
    fn first() {
        second();
    }

    fn second() {}
}

fn late() {}";

/// The names a generated file declares: types `T0`, `T1`, .. and free
/// functions `f0`, `f1`, ..
#[derive(Debug, Clone, Copy)]
struct Names {
    types: usize,
    functions: usize,
}

impl Names {
    fn a_type(self, index: Index) -> String {
        format!("T{}", index.index(self.types))
    }

    fn a_function(self, index: Index) -> String {
        format!("f{}", index.index(self.functions))
    }

    /// Any declared name: a type or a function.
    fn any(self, index: Index) -> String {
        let at = index.index(self.types + self.functions);
        if at < self.types {
            format!("T{at}")
        } else {
            format!("f{}", at - self.types)
        }
    }
}

/// A line of a generated file and the name it uses, when the rule counts
/// the line as a use.
#[derive(Debug, Clone)]
struct Line {
    text: String,
    uses: Option<String>,
}

impl Line {
    fn plain(text: impl Into<String>) -> Self {
        let text = text.into();
        Self { text, uses: None }
    }

    /// A doc comment that names any declaration.
    fn doc(names: Names, index: Index) -> Self {
        Self::plain(format!("/// See {}.", names.any(index)))
    }

    /// A field of type `at`: of a type above it, or `u8` in the first
    /// type.
    fn field(at: usize, index: Index) -> Self {
        if at == 0 {
            return Self::plain("    a: u8,");
        }
        let used = format!("T{}", index.index(at));
        let text = format!("    a: {used},");
        Self {
            text,
            uses: Some(used),
        }
    }
}

/// What a line in the body of a function or a method holds.
#[derive(Debug, Clone, Copy)]
enum Mention {
    /// `let _: T;`: a use of a type.
    TypeUse,
    /// A call of a function as the text writes it, `NAME` standing for the
    /// name: a use when a function calls it; a call from an `impl` is not
    /// one.
    Call(&'static str),
    /// `x.f();`: a method call.
    MethodCall,
    /// `x.f`: a field.
    FieldRead,
    /// `S { f: 0 }`: a field of a struct literal.
    FieldLiteral,
    /// `Other::T`: a path through another type.
    OtherPath,
    /// A comment with any name.
    Comment,
    /// A string literal with any name.
    Text,
}

impl Mention {
    /// What stands for the name of the function in a call.
    const NAME: &str = "NAME";
    const ALL: &[Self] = &[
        Self::TypeUse,
        Self::Call("NAME();"),
        Self::Call("NAME::<u8>();"),
        Self::MethodCall,
        Self::FieldRead,
        Self::FieldLiteral,
        Self::OtherPath,
        Self::Comment,
        Self::Text,
    ];
}

/// Where a body line stands: in the method of the `impl` of type `at`,
/// or in free function `at`.
#[derive(Debug, Clone, Copy)]
enum Owner {
    Impl(usize),
    Function(usize),
}

/// A line of a body: what it holds, and the index that picks the name.
#[derive(Debug, Clone, Copy)]
struct BodyLine {
    mention: Mention,
    index: Index,
}

impl BodyLine {
    fn strategy() -> impl Strategy<Value = Self> {
        (select(Mention::ALL), any::<Index>())
            .prop_map(|(mention, index)| Self { mention, index })
    }

    /// The line in a body of `owner`. An `impl` uses types up to its own
    /// and calls any function; a function uses any type and calls the
    /// functions above it, or `late` when it is the first.
    fn line(self, owner: Owner, names: Names) -> Line {
        let index = self.index;
        let ty = names.a_type(index);
        let function = names.a_function(index);
        let any = names.any(index);
        let (statement, uses) = match (self.mention, owner) {
            (Mention::TypeUse, Owner::Impl(at)) => {
                let used = format!("T{}", index.index(at + 1));
                (format!("let _: {used};"), Some(used))
            }
            (Mention::TypeUse, Owner::Function(_)) => {
                (format!("let _: {ty};"), Some(ty))
            }
            (Mention::Call(call), Owner::Impl(_)) => {
                (call.replace(Mention::NAME, &function), None)
            }
            (Mention::Call(_), Owner::Function(0)) => {
                ("late();".to_owned(), None)
            }
            (Mention::Call(call), Owner::Function(at)) => {
                let used = format!("f{}", index.index(at));
                (call.replace(Mention::NAME, &used), Some(used))
            }
            (Mention::MethodCall, _) => (format!("x.{function}();"), None),
            (Mention::FieldRead, _) => (format!("let _ = x.{function};"), None),
            (Mention::FieldLiteral, _) => {
                (format!("let _ = S {{ {function}: 0 }};"), None)
            }
            (Mention::OtherPath, _) => (format!("let _ = Other::{ty};"), None),
            (Mention::Comment, _) => (format!("// {any}"), None),
            (Mention::Text, _) => (format!("let _ = \"{any}\";"), None),
        };
        let indent = match owner {
            Owner::Impl(_) => "        ",
            Owner::Function(_) => "    ",
        };
        let text = format!("{indent}{statement}");
        Line { text, uses }
    }
}

/// The choices a generated type is built from: a doc comment, an
/// attribute, its fields, and the body of the method of its `impl` when
/// it has one.
#[derive(Debug, Clone)]
struct TypeChoices {
    doc: Option<Index>,
    attribute: Option<&'static str>,
    fields: Vec<Index>,
    methods: Option<Vec<BodyLine>>,
}

/// A declaration and its lines: a type with its `impl`, or a free
/// function, each ending with a blank line. `name_at` is the line of the
/// name among them.
#[derive(Debug, Clone)]
struct Group {
    name: String,
    name_at: usize,
    lines: Vec<Line>,
}

impl Group {
    fn type_strategy(at: usize, names: Names) -> impl Strategy<Value = Self> {
        let doc = option::of(any::<Index>());
        let attribute = option::of(Just("#[derive(Debug)]"));
        let fields = vec(any::<Index>(), 0..=MAX_LINES);
        let methods = option::of(vec(BodyLine::strategy(), 0..=MAX_LINES));
        (doc, attribute, fields, methods).prop_map(
            move |(doc, attribute, fields, methods)| {
                let choices = TypeChoices {
                    doc,
                    attribute,
                    fields,
                    methods,
                };
                Self::of_type(at, names, &choices)
            },
        )
    }

    fn function_strategy(
        at: usize,
        names: Names,
    ) -> impl Strategy<Value = Self> {
        let doc = option::of(any::<Index>());
        let body = vec(BodyLine::strategy(), 0..=MAX_LINES);
        (doc, body).prop_map(move |(doc, body)| {
            Self::of_function(at, names, doc, &body)
        })
    }

    /// Type `at` with a field for each of its field choices, under its
    /// doc comment and attribute, and with an `impl` when it has methods.
    fn of_type(at: usize, names: Names, choices: &TypeChoices) -> Self {
        let name = format!("T{at}");
        let attribute = choices.attribute.map(Line::plain);
        let prefix: Vec<Line> = choices
            .doc
            .map(|index| Line::doc(names, index))
            .into_iter()
            .chain(attribute)
            .collect();
        let name_at = prefix.len();
        let open = Line::plain(format!("struct {name} {{"));
        let fields = choices.fields.iter().map(|&index| Line::field(at, index));
        let methods =
            choices.methods.as_deref().map_or_else(Vec::new, |body| {
                Self::impl_lines(&name, at, names, body)
            });
        let lines = prefix
            .into_iter()
            .chain([open])
            .chain(fields)
            .chain([Line::plain("}")])
            .chain(methods)
            .chain([Line::plain("")])
            .collect();
        Self {
            name,
            name_at,
            lines,
        }
    }

    /// The `impl` of type `at` named `name`, after a blank line, with one
    /// method that holds `body`.
    fn impl_lines(
        name: &str,
        at: usize,
        names: Names,
        body: &[BodyLine],
    ) -> Vec<Line> {
        let open = [
            Line::plain(""),
            Line::plain(format!("impl {name} {{")),
            Line::plain("    fn m() {"),
        ];
        let body = body.iter().map(|line| line.line(Owner::Impl(at), names));
        let close = [Line::plain("    }"), Line::plain("}")];
        open.into_iter().chain(body).chain(close).collect()
    }

    /// Free function `at` that holds `body`, under a doc comment when
    /// asked.
    fn of_function(
        at: usize,
        names: Names,
        doc: Option<Index>,
        body: &[BodyLine],
    ) -> Self {
        let name = format!("f{at}");
        let prefix: Vec<Line> = doc
            .map(|index| Line::doc(names, index))
            .into_iter()
            .collect();
        let name_at = prefix.len();
        let open = Line::plain(format!("fn {name}() {{"));
        let body = body
            .iter()
            .map(|line| line.line(Owner::Function(at), names));
        let lines = prefix
            .into_iter()
            .chain([open])
            .chain(body)
            .chain([Line::plain("}"), Line::plain("")])
            .collect();
        Self {
            name,
            name_at,
            lines,
        }
    }
}

/// A generated file: `use` declarations, the declarations, and the test
/// module or nothing.
#[derive(Debug, Clone)]
struct Layout {
    header: Vec<Line>,
    groups: Vec<Group>,
    tail: Vec<Line>,
}

impl Layout {
    fn strategy() -> impl Strategy<Value = Self> {
        let counts = (1..=MAX_DECLARATIONS, 1..=MAX_DECLARATIONS);
        counts.prop_flat_map(|(types, functions)| {
            let names = Names { types, functions };
            let uses = vec(any::<Index>(), 0..=MAX_LINES);
            let types: Vec<_> = (0..types)
                .map(|at| Group::type_strategy(at, names))
                .collect();
            let functions: Vec<_> = (0..functions)
                .map(|at| Group::function_strategy(at, names))
                .collect();
            let tests = option::of(Just(TESTS));
            (uses, types, functions, tests).prop_map(
                move |(uses, types, functions, tests)| {
                    let groups = [types, functions].concat();
                    Self::new(names, &uses, groups, tests)
                },
            )
        })
    }

    /// A file with a `use` declaration of any name for each of `uses`,
    /// then `groups`, then `tests`, the test module, when given. The name
    /// stands in braces, `use self::{T0 as A0};`: in `use self::T0` it
    /// follows a path, and the rule drops that mention before it looks at
    /// the `use`.
    fn new(
        names: Names,
        uses: &[Index],
        groups: Vec<Group>,
        tests: Option<&str>,
    ) -> Self {
        let header = uses
            .iter()
            .zip(0..)
            .map(|(&index, at)| {
                Line::plain(format!(
                    "use self::{{{} as A{at}}};",
                    names.any(index)
                ))
            })
            .collect();
        let tail = tests.map_or_else(Vec::new, |tests| {
            tests.lines().map(Line::plain).collect()
        });
        Self {
            header,
            groups,
            tail,
        }
    }

    fn lines(&self) -> impl Iterator<Item = &Line> {
        let groups = self.groups.iter().flat_map(|group| &group.lines);
        self.header.iter().chain(groups).chain(&self.tail)
    }

    fn text(&self) -> String {
        self.lines()
            .flat_map(|line| [line.text.as_str(), "\n"])
            .collect()
    }

    /// The names that a declaration other than their own uses.
    fn used_names(&self) -> Vec<String> {
        self.groups
            .iter()
            .flat_map(|group| {
                group
                    .lines
                    .iter()
                    .filter_map(|line| line.uses.clone())
                    .filter(move |used| *used != group.name)
            })
            .collect()
    }

    /// The file with declaration `name` moved below the other ones, above
    /// the test module, and the finding it should get.
    fn with_moved(self, name: &str) -> Misplaced {
        let (moved, others): (Vec<Group>, Vec<Group>) = self
            .groups
            .into_iter()
            .partition(|group| group.name == name);
        let above: usize = others.iter().map(|group| group.lines.len()).sum();
        let name_at = moved.first().map_or(0, |group| group.name_at);
        let name_line = self.header.len() + above + name_at + 1;
        let groups = [others, moved].concat();
        let layout = Self { groups, ..self };
        let first_use = layout
            .lines()
            .position(|line| line.uses.as_deref() == Some(name))
            .map_or(0, |at| at + 1);
        let text = layout.text();
        let name = name.to_owned();
        Misplaced {
            text,
            name,
            name_line,
            first_use,
        }
    }
}

/// A file with one used declaration below the others, and the finding it
/// should get: the line of the name and the line of its first use.
#[derive(Debug, Clone)]
struct Misplaced {
    text: String,
    name: String,
    name_line: usize,
    first_use: usize,
}

impl Misplaced {
    fn strategy() -> impl Strategy<Value = Self> {
        Layout::strategy()
            .prop_filter("a declaration is used", |layout| {
                !layout.used_names().is_empty()
            })
            .prop_flat_map(|layout| {
                let names = layout.used_names();
                (Just(layout), select(names))
            })
            .prop_map(|(layout, name)| layout.with_moved(&name))
    }
}

proptest! {
    #[test]
    fn declarations_above_their_uses_give_no_finding(
        layout in Layout::strategy()
    ) {
        let text = layout.text();

        let report = check_one(&text, Limits::DEFAULT);

        prop_assert!(report.findings().is_empty(), "{report:?}\n{text}");
    }

    #[test]
    fn a_used_declaration_below_the_others_gets_one_finding(
        file in Misplaced::strategy()
    ) {
        let report = check_one(&file.text, Limits::DEFAULT);

        let [finding] = report.findings() else {
            return Err(TestCaseError::fail(format!("{report:?}")));
        };
        let message = format!(
            "{} is declared below its first use at line {}",
            file.name, file.first_use
        );
        prop_assert_eq!(finding.rule(), Rule::ItemOrder);
        prop_assert_eq!(finding.line().get(), file.name_line);
        prop_assert_eq!(finding.message(), message);
    }
}
