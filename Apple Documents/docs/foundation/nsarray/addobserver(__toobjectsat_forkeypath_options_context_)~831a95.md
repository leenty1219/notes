---
title: "addObserver(_:toObjectsAt:forKeyPath:options:context:)"
path: /documentation/foundation/nsarray/addobserver(_:toobjectsat:forkeypath:options:context:)
url: https://developer.apple.com/documentation/foundation/nsarray/addobserver(_:toobjectsat:forkeypath:options:context:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addObserver(_:toObjectsAt:forKeyPath:options:context:)

*Instance Method*

Registers an observer to receive key value observer notifications for the specified key-path relative to the objects at the indexes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addObserver(_ observer: NSObject, toObjectsAt indexes: IndexSet, forKeyPath keyPath: String, options: NSKeyValueObservingOptions = [], context: UnsafeMutableRawPointer?)
```

## Parameters

- `observer`: The observer.
- `indexes`: The index set.
- `keyPath`: The key path, relative to the array, to be observed.
- `options`: The options to be included in the notification.
- `context`: The context passed to the notifications.

## Discussion

The `options` determine what is included in the notifications, and the `context` is passed in the notifications.

This is not merely a convenience method; invoking this method is potentially much faster than repeatedly invoking [`addObserver(_:forKeyPath:options:context:)`](../../objectivec/nsobject-swift.class/addobserver(__forkeypath_options_context_)~f8b213.md).

## See Also

### Key-Value Observing

- [`addObserver(_:forKeyPath:options:context:)`](addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`removeObserver(_:fromObjectsAt:forKeyPath:context:)`](removeobserver(__fromobjectsat_forkeypath_context_)~ed7c26.md) — Raises an exception.
- [`removeObserver(_:fromObjectsAt:forKeyPath:)`](removeobserver(__fromobjectsat_forkeypath_)~fc2400.md) — Removes `anObserver` from all key value observer notifications associated with the specified `keyPath` relative to the array’s objects at `indexes`.
