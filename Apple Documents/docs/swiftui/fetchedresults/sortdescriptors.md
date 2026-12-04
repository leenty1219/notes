---
title: "sortDescriptors"
path: /documentation/swiftui/fetchedresults/sortdescriptors
url: https://developer.apple.com/documentation/swiftui/fetchedresults/sortdescriptors
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# sortDescriptors

*Instance Property*

The request’s sort descriptors, accessed as value types.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@MainActor @preconcurrency var sortDescriptors: [SortDescriptor<Result>] { get nonmutating set }
```

## Discussion

Set this value to cause the associated [`FetchRequest`](../fetchrequest.md) to execute a fetch with a new collection of [`SortDescriptor`](../../foundation/sortdescriptor.md) instances. The order of entities stored in the results collection may change as a result.

If you want to use [`NSSortDescriptor`](../../foundation/nssortdescriptor.md) instances, set [`nsSortDescriptors`](nssortdescriptors.md) instead.

## See Also

### Configuring the associated fetch request

- [`nsPredicate`](nspredicate.md) — The request’s predicate.
- [`nsSortDescriptors`](nssortdescriptors.md) — The request’s sort descriptors, accessed as reference types.
