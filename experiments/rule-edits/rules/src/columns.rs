//! The world's data: small groups of fields, called components. The rules own none of it.
//! Each rule receives only the components it uses. So changing one component rebuilds only its users.
macro_rules! components {
    ($($group:ident { $($name:ident: $kind:ident = $default:expr,)* })*) => {
        $(pub struct $group<'a> { $(pub $name: &'a mut [$kind],)* })*
        pub const DESCRIPTION: &str = concat!($($(stringify!($group), ".", stringify!($name), ":", stringify!($kind), "=", stringify!($default), "\n",)*)*);
        #[allow(non_snake_case)]
        pub struct Everything<'a> { $(pub $group: $group<'a>,)* }
        /// # Safety
        /// `lists` holds one pointer per field above, in order, each to `count` values.
        pub unsafe fn everything<'a>(lists: *const *mut u8, count: usize) -> Everything<'a> {
            let mut next = lists;
            let everything = Everything { $($group: $group { $($name: unsafe {
                let list = std::slice::from_raw_parts_mut((*next).cast::<$kind>(), count);
                next = next.add(1);
                list
            },)* },)* };
            let _ = next;
            everything
        }
        pub fn fingerprint(e: &Everything) -> u64 {
            let mut print = das_math::Fingerprint::new();
            $($(for value in e.$group.$name.iter() { print.add_f64(f64::from(*value)); })*)*
            print.finish()
        }
    };
}
