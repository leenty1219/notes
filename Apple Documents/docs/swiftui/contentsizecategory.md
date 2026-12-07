---
title: "ContentSizeCategory"
path: /documentation/swiftui/contentsizecategory
url: https://developer.apple.com/documentation/swiftui/contentsizecategory
kind: enum
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# ContentSizeCategory

*Enumeration*

The sizes that you can specify for content.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
enum ContentSizeCategory
```

## Topics

### Content size categories

- [`ContentSizeCategory.accessibilityExtraExtraExtraLarge`](contentsizecategory/accessibilityextraextraextralarge.md) *(deprecated)*
- [`ContentSizeCategory.accessibilityExtraExtraLarge`](contentsizecategory/accessibilityextraextralarge.md) *(deprecated)*
- [`ContentSizeCategory.accessibilityExtraLarge`](contentsizecategory/accessibilityextralarge.md) *(deprecated)*
- [`ContentSizeCategory.accessibilityLarge`](contentsizecategory/accessibilitylarge.md) *(deprecated)*
- [`ContentSizeCategory.accessibilityMedium`](contentsizecategory/accessibilitymedium.md) *(deprecated)*
- [`ContentSizeCategory.extraExtraExtraLarge`](contentsizecategory/extraextraextralarge.md) *(deprecated)*
- [`ContentSizeCategory.extraExtraLarge`](contentsizecategory/extraextralarge.md) *(deprecated)*
- [`ContentSizeCategory.extraLarge`](contentsizecategory/extralarge.md) *(deprecated)*
- [`ContentSizeCategory.extraSmall`](contentsizecategory/extrasmall.md) *(deprecated)*
- [`ContentSizeCategory.large`](contentsizecategory/large.md) *(deprecated)*
- [`ContentSizeCategory.medium`](contentsizecategory/medium.md) *(deprecated)*
- [`ContentSizeCategory.small`](contentsizecategory/small.md) *(deprecated)*

### Creating a size category

- [`init(_:)`](contentsizecategory/init(__)~00a2b9.md) — Create a size category from its UIContentSizeCategory equivalent.

### Comparing content size categories

- [`isAccessibilityCategory`](contentsizecategory/isaccessibilitycategory.md) — A Boolean value indicating whether the content size category is one that is associated with accessibility. *(deprecated)*

### Operators

- [`<(_:_:)`](contentsizecategory/_(____)-1iyos~30c7cd.md) — Returns a Boolean value indicating whether the value of the first argument is less than that of the second argument.
- [`>(_:_:)`](contentsizecategory/_(____)-61nui~6989a8.md) — Returns a Boolean value indicating whether the value of the first argument is greater than that of the second argument.
- [`<=(_:_:)`](contentsizecategory/_=(____)-3lvd8~7544d8.md) — Returns a Boolean value indicating whether the value of the first argument is less than or equal to that of the second argument.
- [`>=(_:_:)`](contentsizecategory/_=(____)-3tkt4~467713.md) — Returns a Boolean value indicating whether the value of the first argument is greater than or equal to that of the second argument.

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adjusting text size

- [`textScale(_:isEnabled:)`](view/textscale(__isenabled_)~6c7f69.md) — Applies a text scale to text in the view.
- [`dynamicTypeSize(_:)`](view/dynamictypesize(__)~c3fda2.md) — Sets the Dynamic Type size within the view to the given value.
- [`dynamicTypeSize`](environmentvalues/dynamictypesize.md) — The current Dynamic Type size.
- [`DynamicTypeSize`](dynamictypesize.md) — A Dynamic Type size, which specifies how large scalable content should be.
- [`ScaledMetric`](scaledmetric.md) — A dynamic property that scales a numeric value.
- [`TextVariantPreference`](textvariantpreference.md) — A protocol for controlling the size variant of text views.
- [`FixedTextVariant`](fixedtextvariant.md) — The default text variant preference that chooses the largest available variant.
- [`SizeDependentTextVariant`](sizedependenttextvariant.md) — The size dependent variant preference allows the text to take the available space into account when choosing the variant to display.
