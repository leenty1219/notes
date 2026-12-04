---
title: "addObserver(_:forKeyPath:options:context:)"
path: /documentation/foundation/nsset/addobserver(_:forkeypath:options:context:)
url: https://developer.apple.com/documentation/foundation/nsset/addobserver(_:forkeypath:options:context:)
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
- `keyPath`: The key path, relative to the set, of the property to observe. This value must not be `nil`.
- `options`: A combination of the [`NSKeyValueObservingOptions`](../nskeyvalueobservingoptions.md) values that specifies what is included in observation notifications. For possible values, see [`NSKeyValueObservingOptions`](../nskeyvalueobservingoptions.md).
- `context`: Arbitrary data that is passed to `observer` in [`observeValue(forKeyPath:of:change:context:)`](../../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md).

## Discussion

`NSSet` objects are not observable, so this method raises an exception when invoked on an `NSSet` object. Instead of observing a set, observe the unordered to-many relationship for which the set is the collection of related objects.

## See Also

### Key-Value Observing

- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Raises an exception.
- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Raises an exception.
