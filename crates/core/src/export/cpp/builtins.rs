//! The C++ version of every built-in function.

use crate::runtime::Builtin;

/// The function in `runtime.cpp` for a built-in one, or `None` if only `mdl`
/// has it.
pub fn runner(builtin: Builtin) -> Option<&'static str> {
    Some(match builtin {
        Builtin::Text => "run_text",
        Builtin::Number => "run_number",
        Builtin::Big => "run_big",
        Builtin::Random => "run_random",
        Builtin::Length => "run_length",
        Builtin::Push => "run_push",
        Builtin::Take => "run_take",
        Builtin::Remove => "run_remove",
        Builtin::Has => "run_has",
        Builtin::GetOr => "run_get_or",
        Builtin::Find => "run_find",
        Builtin::Sort => "run_sort",
        Builtin::Smallest => "run_smallest",
        Builtin::Largest => "run_largest",
        Builtin::Below => "run_below",
        Builtin::Above => "run_above",
        Builtin::Sum => "run_sum",
        Builtin::Split => "run_split",
        Builtin::Join => "run_join",
        Builtin::Replace => "run_replace",
        Builtin::Filter => "run_filter",
        Builtin::Kind => "run_kind",
        Builtin::Refuse => "run_refuse",
        Builtin::Now => "run_now",
        Builtin::List => "run_list",
        Builtin::Map => "run_map",
        Builtin::Set => "run_set",
        Builtin::Multiset => "run_multiset",
        Builtin::Heap => "run_heap",
        Builtin::Copy => "run_copy",
        Builtin::Reverse => "run_reverse",
        Builtin::Upper => "run_upper",
        Builtin::Lower => "run_lower",
        Builtin::Trim => "run_trim",
        Builtin::CodeOf => "run_ord",
        Builtin::CharOf => "run_chr",
        Builtin::Absolute => "run_abs",
        Builtin::Root => "run_sqrt",
        Builtin::Round => "run_round",
        Builtin::Floor => "run_floor",
        Builtin::Ceiling => "run_ceil",
        Builtin::Sine => "run_sin",
        Builtin::Cosine => "run_cos",
        Builtin::Tangent => "run_tan",
        Builtin::ArcSine => "run_asin",
        Builtin::ArcCosine => "run_acos",
        Builtin::ArcTangent => "run_atan2",
        Builtin::Logarithm => "run_log",
        Builtin::Exponential => "run_exp",
        Builtin::CommonDivisor => "run_gcd",
        Builtin::CommonMultiple => "run_lcm",
        Builtin::NextPermutation => "run_next_permutation",
        Builtin::Permutations => "run_permutations",
        Builtin::ReadFile
        | Builtin::WriteFile
        | Builtin::Date
        | Builtin::ToJson
        | Builtin::FromJson
        | Builtin::Args
        | Builtin::SortBy
        | Builtin::ItemsOf => return None,
    })
}
