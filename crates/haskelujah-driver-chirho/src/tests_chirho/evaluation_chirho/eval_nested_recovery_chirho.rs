// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! An error raised inside a primitive's nested evaluation is caught by the
//! handler around the primitive, and the program goes on. Of the primitives
//! that used to drop the interrupted stack on an error, only `modifySTRef`
//! is reached from source, through this pipeline's own `runST` form: its
//! prelude defines `modifyIORef` and `interact` lazily in Haskell, so source
//! never reaches those two primitives, and the machine tests cover them.
//! workflow: next-pipeline-chirho/interpreter-space-chirho (nested runs)

use crate::eval_source_with_machine_chirho;
use haskelujah_span_chirho::SourceMapChirho;

#[test]
fn modify_stref_error_reaches_the_enclosing_handler_chirho() {
    let source_chirho = "\
module Test where
boom _ = error \"boom\"
main = do
  catch (putStrLn (show (runST (let ref = newSTRef 10 in seq (modifySTRef ref boom) (readSTRef ref))))) (\\_ -> putStrLn \"caught\")
  putStrLn \"after\"
";
    let mut source_map_chirho = SourceMapChirho::new_chirho();
    let (_value_chirho, machine_chirho) = eval_source_with_machine_chirho(
        source_chirho,
        &mut source_map_chirho,
        "TestChirho.hs",
        None,
    )
    .unwrap_or_else(|failure_chirho| panic!("the handler did not catch: {failure_chirho}"));
    assert_eq!(machine_chirho.io_output_chirho, "caught\nafter\n");
}
