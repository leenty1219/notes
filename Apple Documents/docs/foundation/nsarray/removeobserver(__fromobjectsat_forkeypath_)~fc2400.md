---
title: "removeObserver(_:fromObjectsAt:forKeyPath:)"
path: /documentation/foundation/nsarray/removeobserver(_:fromobjectsat:forkeypath:)
url: https://developer.apple.com/documentation/foundation/nsarray/removeobserver(_:fromobjectsat:forkeypath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObserver(_:fromObjectsAt:forKeyPath:)

*Instance Method*

Removes `anObserver` from all key value observer notifications associated with the specified `keyPath` relative to the array’s objects at `indexes`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObserver(_ observer: NSObject, fromObjectsAt indexes: IndexSet, forKeyPath keyPath: String)
```

## Parameters

- `observer`: The observer.
- `indexes`: The index set.
- `keyPath`: The key path, relative to the array, to be observed.

## Discussion

This is not merely a convenience method; invoking this method is potentially much faster than repeatedly invoking [`removeObserver(_:forKeyPath:)`](../../objectivec/nsobject-swift.class/removeobserver(__forkeypath_)~1f2c25.md).

## See Also

### Key-Value Observing

- [`addObserver(_:forKeyPath:options:context:)`](addobserver(__forkeypath_options_context_)~f8b213.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`removeObserver(_:fromObjectsAt:forKeyPath:context:)`](removeobserver(__fromobjectsat_forkeypath_context_)~ed7c26.md) — Raises an exception.
- [`addObserver(_:toObjectsAt:forKeyPath:options:context:)`](addobserver(__toobjectsat_forkeypath_options_context_)~831a95.md) — Registers an observer to receive key value observer notifications for the specified key-path relative to the objects at the indexes.
