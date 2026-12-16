# Zacess contrast core

We calculate WCAG contrast ratios and simulate colour vision differences in sRGB.

```rust
use zacess_contrast_core::{Rgb, contrast_ratio};
assert_eq!(contrast_ratio(Rgb::BLACK, Rgb::WHITE), 21.0);
```
