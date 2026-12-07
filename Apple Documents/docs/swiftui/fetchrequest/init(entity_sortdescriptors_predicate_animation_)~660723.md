---
title: "init(entity:sortDescriptors:predicate:animation:)"
path: /documentation/swiftui/fetchrequest/init(entity:sortdescriptors:predicate:animation:)
url: https://developer.apple.com/documentation/swiftui/fetchrequest/init(entity:sortdescriptors:predicate:animation:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(entity:sortDescriptors:predicate:animation:)

*Initializer*

Creates a fetch request for a specified entity description, based on a predicate and sort parameters.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency init(entity: NSEntityDescription, sortDescriptors: [NSSortDescriptor], predicate: NSPredicate? = nil, animation: Animation? = nil)
```

## Parameters

- `entity`: The description of the Core Data entity to fetch.
- `sortDescriptors`: An array of sort descriptors that define the sort order of the fetched results.
- `predicate`: An [`NSPredicate`](../../foundation/nspredicate.md) instance that defines logical conditions used to filter the fetched results.
- `animation`: The animation to use for user interface changes that result from changes to the fetched results.

## Discussion

Use this initializer if you need to explicitly specify the entity type for the request. If you specify a placeholder `Result` type in the request declaration, use the [`init(sortDescriptors:predicate:animation:)`](init(sortdescriptors_predicate_animation_)~c57be1.md) initializer to let the request infer the entity type. If you need more control over the fetch request configuration, use [`init(fetchRequest:animation:)`](init(fetchrequest_animation_)~eadb20.md).

## See Also

### Creating a fetch request

- [`init(sortDescriptors:predicate:animation:)`](init(sortdescriptors_predicate_animation_)~c57be1.md) — Creates a fetch request based on a predicate and reference type sort parameters.
