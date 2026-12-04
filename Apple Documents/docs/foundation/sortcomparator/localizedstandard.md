---
title: "localizedStandard"
path: /documentation/foundation/sortcomparator/localizedstandard
url: https://developer.apple.com/documentation/foundation/sortcomparator/localizedstandard
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# localizedStandard

*Type Property*

A comparator that compares a string using a localized, numeric comparison in the current locale.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var localizedStandard: String.Comparator { get }
```

## Discussion

Compares [`String`](../../swift/string.md) in a manner similar to the Finder.

## See Also

### Inspecting a Comparator

- [`order`](order.md) — The sort order that the comparator uses to compare.
- [`localized`](localized.md) — A comparator that compares a string using a localized comparison in the current locale.
