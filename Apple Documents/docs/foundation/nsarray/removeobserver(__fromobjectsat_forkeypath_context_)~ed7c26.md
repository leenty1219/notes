---
title: "removeObserver(_:fromObjectsAt:forKeyPath:context:)"
path: /documentation/foundation/nsarray/removeobserver(_:fromobjectsat:forkeypath:context:)
url: https://developer.apple.com/documentation/foundation/nsarray/removeobserver(_:fromobjectsat:forkeypath:context:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObserver(_:fromObjectsAt:forKeyPath:context:)

*Instance Method*

Raises an exception.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObserver(_ observer: NSObject, fromObjectsAt indexes: IndexSet, forKeyPath keyPath: String, context: UnsafeMutableRawPointer?)
```

## Parameters

- `observer`: The object to remove as an observer.
- `indexes`: The index set.
- `keyPath`: A key-path, relative to the array, for which `observer` is registered to receive KVO change notifications. This value must not be `nil`.
- `context`: The context passed to the notifications.

## Discussion

`NSArray` objects are not observable, so this method raises an exception when invoked on an `NSArray` object. Instead of observing an array, observe the to-many relationship for which the array is the collection of related objects.

## See Also

### Key-Value Observing

- [`addObserver(_:forKeyPath:options:context:)`](addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`addObserver(_:toObjectsAt:forKeyPath:options:context:)`](addobserver(__toobjectsat_forkeypath_options_context_)~831a95.md) — Registers an observer to receive key value observer notifications for the specified key-path relative to the objects at the indexes.
- [`removeObserver(_:fromObjectsAt:forKeyPath:)`](removeobserver(__fromobjectsat_forkeypath_)~fc2400.md) — Removes `anObserver` from all key value observer notifications associated with the specified `keyPath` relative to the array’s objects at `indexes`.
