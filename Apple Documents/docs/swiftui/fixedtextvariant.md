---
title: "FixedTextVariant"
path: /documentation/swiftui/fixedtextvariant
url: https://developer.apple.com/documentation/swiftui/fixedtextvariant
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# FixedTextVariant

*Structure*

The default text variant preference that chooses the largest available variant.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct FixedTextVariant
```

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TextVariantPreference`](textvariantpreference.md) — A protocol for controlling the size variant of text views.

## See Also

### Adjusting text size

- [`textScale(_:isEnabled:)`](view/textscale(__isenabled_)~6c7f69.md) — Applies a text scale to text in the view.
- [`dynamicTypeSize(_:)`](view/dynamictypesize(__)~c3fda2.md) — Sets the Dynamic Type size within the view to the given value.
- [`dynamicTypeSize`](environmentvalues/dynamictypesize.md) — The current Dynamic Type size.
- [`DynamicTypeSize`](dynamictypesize.md) — A Dynamic Type size, which specifies how large scalable content should be.
- [`ScaledMetric`](scaledmetric.md) — A dynamic property that scales a numeric value.
- [`TextVariantPreference`](textvariantpreference.md) — A protocol for controlling the size variant of text views.
- [`SizeDependentTextVariant`](sizedependenttextvariant.md) — The size dependent variant preference allows the text to take the available space into account when choosing the variant to display.
- [`ContentSizeCategory`](contentsizecategory.md) — The sizes that you can specify for content. *(deprecated)*
