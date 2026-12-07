---
title: "nsPredicate"
path: /documentation/swiftui/fetchedresults/nspredicate
url: https://developer.apple.com/documentation/swiftui/fetchedresults/nspredicate
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# nsPredicate

*Instance Property*

The request’s predicate.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@MainActor @preconcurrency var nsPredicate: NSPredicate? { get nonmutating set }
```

## Discussion

Set this value to cause the associated [`FetchRequest`](../fetchrequest.md) to execute a fetch with a new predicate, producing an updated collection of results.

## See Also

### Configuring the associated fetch request

- [`sortDescriptors`](sortdescriptors.md) — The request’s sort descriptors, accessed as value types.
- [`nsSortDescriptors`](nssortdescriptors.md) — The request’s sort descriptors, accessed as reference types.
