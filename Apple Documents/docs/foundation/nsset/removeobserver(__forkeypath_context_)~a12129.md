---
title: "removeObserver(_:forKeyPath:context:)"
path: /documentation/foundation/nsset/removeobserver(_:forkeypath:context:)
url: https://developer.apple.com/documentation/foundation/nsset/removeobserver(_:forkeypath:context:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObserver(_:forKeyPath:context:)

*Instance Method*

Raises an exception.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObserver(_ observer: NSObject, forKeyPath keyPath: String, context: UnsafeMutableRawPointer?)
```

## Parameters

- `observer`: The object to remove as an observer.
- `keyPath`: A key-path, relative to the set, for which `observer` is registered to receive KVO change notifications. This value must not be `nil`.
- `context`: Arbitrary data that is passed to `observer` in [`observeValue(forKeyPath:of:change:context:)`](../../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md).

## Discussion

`NSSet` objects are not observable, so this method raises an exception when invoked on an `NSSet` object. Instead of observing a set, observe the unordered to-many relationship for which the set is the collection of related objects.

## See Also

### Key-Value Observing

- [`addObserver(_:forKeyPath:options:context:)`](addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
