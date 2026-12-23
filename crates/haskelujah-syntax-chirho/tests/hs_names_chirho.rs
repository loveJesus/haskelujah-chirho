// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Names: one name for one thing, and built-in notation known by its spelling.

use haskelujah_syntax::hs_chirho::*;

fn internal_chirho(module_chirho: &str) -> ModuleChirho {
    ModuleChirho::new_chirho("ghc-internal", module_chirho)
}

#[test]
fn an_original_name_is_one_name_chirho() {
    let module_chirho = ModuleChirho::new_chirho("main", "NamesTestChirho");
    let occ_chirho = OccNameChirho::var_chirho("f");
    let used_chirho = external_name_chirho(module_chirho, occ_chirho);
    let bound_chirho = global_binder_chirho(
        module_chirho,
        occ_chirho,
        haskelujah_span_chirho::SpanChirho::DUMMY_CHIRHO,
    );
    assert_eq!(used_chirho, bound_chirho);
    assert_ne!(
        used_chirho,
        external_name_chirho(module_chirho, OccNameChirho::data_chirho("f"))
    );
    let local_chirho = NameChirho::internal_chirho(occ_chirho, used_chirho.span_chirho());
    assert_ne!(used_chirho, local_chirho);
}

/// An interface spells a tuple as text; the parser asks for it by arity. Both get one name.
#[test]
fn notation_is_known_by_module_and_text_chirho() {
    use BoxityChirho::{BoxedChirho, UnboxedChirho};
    use WiredThingChirho as T;
    let (types_chirho, tuple_chirho) = ("GHC.Internal.Types", "GHC.Internal.Tuple");
    let cases_chirho = [
        (T::TupleTyConChirho(BoxedChirho, 0), tuple_chirho, "Unit"),
        (T::TupleTyConChirho(BoxedChirho, 3), tuple_chirho, "Tuple3"),
        (
            T::TupleTyConChirho(UnboxedChirho, 2),
            types_chirho,
            "Tuple2#",
        ),
        (T::TupleDataConChirho(BoxedChirho, 0), tuple_chirho, "()"),
        (
            T::TupleDataConChirho(BoxedChirho, 1),
            tuple_chirho,
            "MkSolo",
        ),
        (T::TupleDataConChirho(BoxedChirho, 3), tuple_chirho, "(,,)"),
        (
            T::TupleDataConChirho(UnboxedChirho, 0),
            types_chirho,
            "(##)",
        ),
        (
            T::TupleDataConChirho(UnboxedChirho, 2),
            types_chirho,
            "(#,#)",
        ),
        (T::SumTyConChirho(2), types_chirho, "Sum2#"),
        (T::SumDataConChirho(0, 2), types_chirho, "(# _| #)"),
        (T::SumDataConChirho(1, 3), types_chirho, "(# |_| #)"),
        (T::SumDataConChirho(2, 5), types_chirho, "(# | |_| | #)"),
        (T::ListTyConChirho, types_chirho, "List"),
        (T::NilDataConChirho, types_chirho, "[]"),
        (T::ConsDataConChirho, types_chirho, ":"),
        (T::FunTyConChirho, types_chirho, "->"),
    ];
    for (thing_chirho, module_chirho, text_chirho) in cases_chirho {
        let name_chirho = thing_chirho.name_chirho();
        assert_eq!(name_chirho.text_chirho(), text_chirho);
        let occ_chirho = name_chirho.occ_chirho();
        let found_chirho = external_name_chirho(internal_chirho(module_chirho), occ_chirho);
        assert_eq!(found_chirho, name_chirho, "{text_chirho}");
        assert_eq!(found_chirho.wired_thing_chirho(), Some(thing_chirho));
    }
    // The same spelling in another module is an ordinary name.
    let other_chirho = external_name_chirho(
        internal_chirho("GHC.Internal.Base"),
        OccNameChirho::tc_chirho("List"),
    );
    assert_eq!(other_chirho.wired_thing_chirho(), None);
}

/// `setRdrNameSpace`: a type read as a constructor, and back.
#[test]
fn a_tuple_type_becomes_its_constructor_chirho() {
    let boxed_chirho = BoxityChirho::BoxedChirho;
    let type_chirho =
        RdrNameChirho::wired_chirho(WiredThingChirho::TupleTyConChirho(boxed_chirho, 2));
    let data_chirho =
        RdrNameChirho::wired_chirho(WiredThingChirho::TupleDataConChirho(boxed_chirho, 2));
    assert_eq!(
        type_chirho.in_space_chirho(NameSpaceChirho::DataNameChirho),
        data_chirho
    );
    assert_eq!(
        data_chirho.in_space_chirho(NameSpaceChirho::TcClsNameChirho),
        type_chirho
    );
    let plain_chirho = RdrNameChirho::unqual_chirho(NameSpaceChirho::TcClsNameChirho, "T");
    assert_eq!(
        plain_chirho.in_space_chirho(NameSpaceChirho::DataNameChirho),
        RdrNameChirho::unqual_chirho(NameSpaceChirho::DataNameChirho, "T")
    );
}
