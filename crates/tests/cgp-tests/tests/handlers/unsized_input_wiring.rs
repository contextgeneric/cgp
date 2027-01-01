//! Contexts that choose a borrowed handler by an unsized input, such as `str` and a slice, by path
//! and by nested tables.
//!
//! See cgp-knowledge-base/cgp/reference/components/computer.md and
//! cgp-knowledge-base/cgp/reference/providers/use_delegate.md.

use cgp::core::component::UseDelegate;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{
    AsyncComputerRefComponent, CanComputeAsyncRef, CanComputeRef, CanHandleRef, CanTryComputeRef,
    ComputerRefComponent, HandlerRefComponent, TryComputerRefComponent, UseInputDelegate,
};
use cgp::prelude::*;
use futures::executor::block_on;

/// A key in square brackets is a list of keys, so the slice has a name.
type Bytes = [u8];

const CODE: PhantomData<()> = PhantomData;

#[cgp_computer]
fn text_len(text: &str) -> usize {
    text.len()
}

#[cgp_computer]
fn sum_bytes(bytes: &[u8]) -> u32 {
    bytes.iter().map(|byte| u32::from(*byte)).sum()
}

/// Chooses the provider by the input, through the paths of `open`.
pub struct ByPath;

delegate_components! {
    ByPath {
        open {
            ComputerRefComponent,
            TryComputerRefComponent,
            AsyncComputerRefComponent,
            HandlerRefComponent,
        };

        ErrorTypeProviderComponent: UseType<String>,

        @ComputerRefComponent.<Code> Code.str: TextLen,
        @ComputerRefComponent.<Code> Code.Bytes: SumBytes,
        @TryComputerRefComponent.<Code> Code.str: TextLen,
        @AsyncComputerRefComponent.<Code> Code.str: TextLen,
        @HandlerRefComponent.<Code> Code.str: TextLen,
    }
}

check_components! {
    ByPath {
        [
            ComputerRefComponent,
            TryComputerRefComponent,
            AsyncComputerRefComponent,
            HandlerRefComponent,
        ]: ((), str),
        ComputerRefComponent: ((), Bytes),
    }
}

/// Chooses the provider by the code and then by the input, through nested tables.
pub struct ByTable;

delegate_components! {
    ByTable {
        ComputerRefComponent: UseDelegate<new CodeTable {
            (): UseInputDelegate<new InputTable {
                str: TextLen,
                Bytes: SumBytes,
            }>,
        }>,
    }
}

// Property: for all contexts that choose the provider by the input, an entry for an unsized type
//   serves it, whether the choice is by path or by nested tables.
// Relies on: the property of a function over a text in `unsized_inputs.rs`.
#[test]
fn an_unsized_input_chooses_its_provider() {
    assert_eq!(ByPath.compute_ref(CODE, "abc"), 3);
    assert_eq!(ByPath.compute_ref(CODE, [1u8, 2, 3].as_slice()), 6);
    assert_eq!(ByPath.try_compute_ref(CODE, "abc"), Ok(3));
    assert_eq!(block_on(ByPath.compute_async_ref(CODE, "abc")), 3);
    assert_eq!(block_on(ByPath.handle_ref(CODE, "abc")), Ok(3));

    assert_eq!(ByTable.compute_ref(CODE, "abc"), 3);
    assert_eq!(ByTable.compute_ref(CODE, [1u8, 2, 3].as_slice()), 6);
}
