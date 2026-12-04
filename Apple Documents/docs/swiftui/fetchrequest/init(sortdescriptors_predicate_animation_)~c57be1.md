---
title: "init(sortDescriptors:predicate:animation:)"
path: /documentation/swiftui/fetchrequest/init(sortdescriptors:predicate:animation:)
url: https://developer.apple.com/documentation/swiftui/fetchrequest/init(sortdescriptors:predicate:animation:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(sortDescriptors:predicate:animation:)

*Initializer*

Creates a fetch request based on a predicate and reference type sort parameters.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency init(sortDescriptors: [NSSortDescriptor], predicate: NSPredicate? = nil, animation: Animation? = nil)
```

## Parameters

- `sortDescriptors`: An array of sort descriptors that define the sort order of the fetched results.
- `predicate`: An [`NSPredicate`](../../foundation/nspredicate.md) instance that defines logical conditions used to filter the fetched results.
- `animation`: The animation to use for user interface changes that result from changes to the fetched results.

## Discussion

The request gets the entity type from the `Result` instance by calling that managed object’s [`entity()`](../../coredata/nsmanagedobject/entity().md) type method. If you need to specify the entity type explicitly, use the [`init(entity:sortDescriptors:predicate:animation:)`](init(entity_sortdescriptors_predicate_animation_)~660723.md) initializer instead. If you need more control over the fetch request configuration, use [`init(fetchRequest:animation:)`](init(fetchrequest_animation_)~eadb20.md).

## See Also

### Creating a fetch request

- [`init(entity:sortDescriptors:predicate:animation:)`](init(entity_sortdescriptors_predicate_animation_)~660723.md) — Creates a fetch request for a specified entity description, based on a predicate and sort parameters.
