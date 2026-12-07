---
title: "DynamicTypeSize"
path: /documentation/swiftui/dynamictypesize
url: https://developer.apple.com/documentation/swiftui/dynamictypesize
kind: enum
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# DynamicTypeSize

*Enumeration*

A Dynamic Type size, which specifies how large scalable content should be.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum DynamicTypeSize
```

## Overview

Read this value from the environment to adapt a layout to the text size someone chooses in system settings. The sizes are ordered, so you can compare them to find out how much room the text needs.

```swift
struct BatteryLabel: View {
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    var body: some View {
        if dynamicTypeSize >= .accessibility1 {
            VStack {
                BatteryIcon()
                Text("Charging")
            }
        } else {
            HStack {
                BatteryIcon()
                Text("Charging")
            }
        }
    }
}
```

The five sizes whose names begin with `accessibility` are much larger than the rest. Check [`isAccessibilitySize`](dynamictypesize/isaccessibilitysize.md) when you want to change a layout for those sizes without comparing sizes yourself.

For more information, see [Typography](https://developer.apple.com/design/human-interface-guidelines/typography) in the Human Interface Guidelines.

## Topics

### Getting type sizes

- [`DynamicTypeSize.xSmall`](dynamictypesize/xsmall.md) — An extra small size.
- [`DynamicTypeSize.small`](dynamictypesize/small.md) — A small size.
- [`DynamicTypeSize.medium`](dynamictypesize/medium.md) — A medium size.
- [`DynamicTypeSize.large`](dynamictypesize/large.md) — A large size.
- [`DynamicTypeSize.xLarge`](dynamictypesize/xlarge.md) — An extra large size.
- [`DynamicTypeSize.xxLarge`](dynamictypesize/xxlarge.md) — An extra extra large size.
- [`DynamicTypeSize.xxxLarge`](dynamictypesize/xxxlarge.md) — An extra extra extra large size.

### Getting accessibility type sizes

- [`DynamicTypeSize.accessibility1`](dynamictypesize/accessibility1.md) — The first accessibility size.
- [`DynamicTypeSize.accessibility2`](dynamictypesize/accessibility2.md) — The second accessibility size.
- [`DynamicTypeSize.accessibility3`](dynamictypesize/accessibility3.md) — The third accessibility size.
- [`DynamicTypeSize.accessibility4`](dynamictypesize/accessibility4.md) — The fourth accessibility size.
- [`DynamicTypeSize.accessibility5`](dynamictypesize/accessibility5.md) — The fifth accessibility size.
- [`isAccessibilitySize`](dynamictypesize/isaccessibilitysize.md) — A Boolean value indicating whether the size is one that is associated with accessibility.

### Creating a type size

- [`init(_:)`](dynamictypesize/init(__)~00a2b9.md) — Create a Dynamic Type size from its `UIContentSizeCategory` equivalent.

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adjusting text size

- [`textScale(_:isEnabled:)`](view/textscale(__isenabled_)~6c7f69.md) — Applies a text scale to text in the view.
- [`dynamicTypeSize(_:)`](view/dynamictypesize(__)~c3fda2.md) — Sets the Dynamic Type size within the view to the given value.
- [`dynamicTypeSize`](environmentvalues/dynamictypesize.md) — The current Dynamic Type size.
- [`ScaledMetric`](scaledmetric.md) — A dynamic property that scales a numeric value.
- [`TextVariantPreference`](textvariantpreference.md) — A protocol for controlling the size variant of text views.
- [`FixedTextVariant`](fixedtextvariant.md) — The default text variant preference that chooses the largest available variant.
- [`SizeDependentTextVariant`](sizedependenttextvariant.md) — The size dependent variant preference allows the text to take the available space into account when choosing the variant to display.
- [`ContentSizeCategory`](contentsizecategory.md) — The sizes that you can specify for content. *(deprecated)*
