---
title: "addObserver(_:forKeyPath:options:context:)"
path: /documentation/foundation/nsarray/addobserver(_:forkeypath:options:context:)
url: https://developer.apple.com/documentation/foundation/nsarray/addobserver(_:forkeypath:options:context:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addObserver(_:forKeyPath:options:context:)

*Instance Method*

Raises an exception.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addObserver(_ observer: NSObject, forKeyPath keyPath: String, options: NSKeyValueObservingOptions = [], context: UnsafeMutableRawPointer?)
```

## Parameters

- `observer`: The object to register for KVO notifications. The observer must implement the key-value observing method [`observeValue(forKeyPath:of:change:context:)`](../../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md).
- `keyPath`: The key path, relative to the array, of the property to observe. This value must not be `nil`.
- `options`: A combination of [`NSKeyValueObservingOptions`](../nskeyvalueobservingoptions.md) values that specifies what is included in observation notifications.
- `context`: Arbitrary data that is passed to `observer` in [`observeValue(forKeyPath:of:change:context:)`](../../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md).

## Discussion

`NSArray` objects are not observable, so this method raises an exception when invoked on an `NSArray` object. Instead of observing an array, observe the to-many relationship for which the array is the collection of related objects.

## See Also

### Key-Value Observing

- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`removeObserver(_:fromObjectsAt:forKeyPath:context:)`](removeobserver(__fromobjectsat_forkeypath_context_)~ed7c26.md) — Raises an exception.
- [`addObserver(_:toObjectsAt:forKeyPath:options:context:)`](addobserver(__toobjectsat_forkeypath_options_context_)~831a95.md) — Registers an observer to receive key value observer notifications for the specified key-path relative to the objects at the indexes.
- [`removeObserver(_:fromObjectsAt:forKeyPath:)`](removeobserver(__fromobjectsat_forkeypath_)~fc2400.md) — Removes `anObserver` from all key value observer notifications associated with the specified `keyPath` relative to the array’s objects at `indexes`.
