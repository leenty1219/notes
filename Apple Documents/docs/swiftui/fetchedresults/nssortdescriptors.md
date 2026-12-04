---
title: "nsSortDescriptors"
path: /documentation/swiftui/fetchedresults/nssortdescriptors
url: https://developer.apple.com/documentation/swiftui/fetchedresults/nssortdescriptors
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# nsSortDescriptors

*Instance Property*

The request’s sort descriptors, accessed as reference types.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@MainActor @preconcurrency var nsSortDescriptors: [NSSortDescriptor] { get nonmutating set }
```

## Discussion

Set this value to cause the associated [`FetchRequest`](../fetchrequest.md) to execute a fetch with a new collection of [`NSSortDescriptor`](../../foundation/nssortdescriptor.md) instances. The order of managed objects stored in the results collection may change as a result.

If you want to use [`SortDescriptor`](../../foundation/sortdescriptor.md) instances, set [`sortDescriptors`](sortdescriptors.md) instead.

## See Also

### Configuring the associated fetch request

- [`nsPredicate`](nspredicate.md) — The request’s predicate.
- [`sortDescriptors`](sortdescriptors.md) — The request’s sort descriptors, accessed as value types.
