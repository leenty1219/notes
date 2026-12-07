---
title: "dynamicTypeSize"
path: /documentation/swiftui/environmentvalues/dynamictypesize
url: https://developer.apple.com/documentation/swiftui/environmentvalues/dynamictypesize
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# dynamicTypeSize

*Instance Property*

The current Dynamic Type size.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var dynamicTypeSize: DynamicTypeSize { get set }
```

## Discussion

This value changes as the user’s chosen Dynamic Type size changes. The default value is device-dependent.

When limiting the Dynamic Type size, consider if adding a large content view with [`accessibilityShowsLargeContentViewer()`](../view/accessibilityshowslargecontentviewer().md) would be appropriate.

On macOS, this value cannot be changed by users and does not affect the text size.

## See Also

### Adjusting text size

- [`textScale(_:isEnabled:)`](../view/textscale(__isenabled_)~6c7f69.md) — Applies a text scale to text in the view.
- [`dynamicTypeSize(_:)`](../view/dynamictypesize(__)~c3fda2.md) — Sets the Dynamic Type size within the view to the given value.
- [`DynamicTypeSize`](../dynamictypesize.md) — A Dynamic Type size, which specifies how large scalable content should be.
- [`ScaledMetric`](../scaledmetric.md) — A dynamic property that scales a numeric value.
- [`TextVariantPreference`](../textvariantpreference.md) — A protocol for controlling the size variant of text views.
- [`FixedTextVariant`](../fixedtextvariant.md) — The default text variant preference that chooses the largest available variant.
- [`SizeDependentTextVariant`](../sizedependenttextvariant.md) — The size dependent variant preference allows the text to take the available space into account when choosing the variant to display.
- [`ContentSizeCategory`](../contentsizecategory.md) — The sizes that you can specify for content. *(deprecated)*
