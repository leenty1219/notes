---
title: "ObjectWillChangePublisher"
path: /documentation/combine/observableobject/objectwillchangepublisher
url: https://developer.apple.com/documentation/combine/observableobject/objectwillchangepublisher
kind: associatedtype
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ObjectWillChangePublisher

*Associated Type*

The type of publisher that emits before the object has changed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
associatedtype ObjectWillChangePublisher : Publisher = ObservableObjectPublisher where Self.ObjectWillChangePublisher.Failure == Never
```

## See Also

### Publishing changes

- [`objectWillChange`](objectwillchange.md) — A publisher that emits before the object has changed.
