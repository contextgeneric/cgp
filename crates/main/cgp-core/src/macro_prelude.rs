pub use core::marker::PhantomData;

pub use cgp_async_macro::async_trait;
pub use cgp_base::macro_prelude::{ConcatPath, FormattedArguments, PathCons};
pub use cgp_component::{
    AsDyn, CanUseComponent, DefaultNamespace, DelegateComponent, IsProviderFor, RedirectLookup,
    UseContext, UseDelegate, UseDispatch, UseDyn, UseFields, WithContext, WithProvider,
};
pub use cgp_error::{
    CanRaiseError, CanRaiseErrorWithContext, CanWrapError, CanWrapErrorWithContext, HasErrorType,
};
pub use cgp_field::functions::copy_value;
pub use cgp_field::impls::{
    CanBuildFrom, CopyField, IsMut, IsNothing, IsPresent, IsRef, IsVoid, UseField,
};
pub use cgp_field::traits::{
    BuildField, ExtractField, FieldGetter, FinalizeBuild, FinalizeExtract, FromFields, FromVariant,
    HasBuilder, HasExtractor, HasExtractorMut, HasExtractorRef, HasField, HasFieldMut, HasFields,
    HasFieldsRef, IntoBuilder, IsCompositeBuilderStep, IsFieldBuilderStep, IsRecordBuilderStep,
    MapType, MapTypeRef, MutFieldGetter, OptionAsRef, PartialData, ToFields, ToFieldsRef,
    UpdateField, ValueGetter,
};
pub use cgp_field::types::{Chars, Cons, Either, Field, Index, Life, MRef, Nil, Symbol, Void};
pub use cgp_log::{
    AnyLogLevel, CanLog, CanLogWithContext, LevelDebug, LevelError, LevelInfo, LevelTrace,
    LevelWarn,
};
pub use cgp_log_extra::{
    CanFilterLog, LogDebug, LogDisplay, LogEvent, LogFields, LogSite, LogValue,
};
pub use cgp_macro::{
    BuildField, CgpData, CgpRecord, CgpVariant, Enum, ExtractField, FromVariant, HasField,
    HasFields, Path, Product, Struct, Sum, Symbol, cgp_auto_dispatch, cgp_auto_getter, cgp_builder,
    cgp_component, cgp_fn, cgp_getter, cgp_impl, cgp_module, cgp_namespace, cgp_new_provider,
    cgp_provider, cgp_type, check_components, delegate_and_check_components, delegate_components,
    product,
};
pub use cgp_type::{HasType, TypeProvider, UseType};
