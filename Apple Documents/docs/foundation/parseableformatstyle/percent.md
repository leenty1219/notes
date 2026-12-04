---
title: "percent"
path: /documentation/foundation/parseableformatstyle/percent
url: https://developer.apple.com/documentation/foundation/parseableformatstyle/percent
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# percent

*Type Property*

A style for formatting decimal values as a percent representation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var percent: Decimal.FormatStyle.Percent { get }
```

## Discussion

Use this type property when the call point allows the use of [`Decimal.FormatStyle`](../decimal/formatstyle.md). You typically do this when calling the [`formatted(_:)`](../decimal/formatted(__)~a4aaa2.md) method of [`Decimal`](../decimal.md).
