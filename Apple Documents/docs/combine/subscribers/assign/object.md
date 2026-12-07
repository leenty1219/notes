---
title: "object"
path: /documentation/combine/subscribers/assign/object
url: https://developer.apple.com/documentation/combine/subscribers/assign/object
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# object

*Instance Property*

The object that contains the property to assign.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final var object: Root? { get }
```

## Discussion

The subscriber holds a strong reference to this object until the upstream publisher calls [`receive(completion:)`](../../subscriber/receive(completion_)~1fb3fb.md), at which point the subscriber sets this property to `nil`.

## See Also

### Inspecting the assigned property

- [`keyPath`](keypath.md) — The key path that indicates the property to assign.
