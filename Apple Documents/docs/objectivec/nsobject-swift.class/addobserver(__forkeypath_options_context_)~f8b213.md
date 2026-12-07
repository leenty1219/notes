---
title: "addObserver(_:forKeyPath:options:context:)"
path: /documentation/objectivec/nsobject-swift.class/addobserver(_:forkeypath:options:context:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/addobserver(_:forkeypath:options:context:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# addObserver(_:forKeyPath:options:context:)

*Instance Method*

Registers the observer object to receive KVO notifications for the key path relative to the object receiving this message.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func addObserver(_ observer: NSObject, forKeyPath keyPath: String, options: NSKeyValueObservingOptions = [], context: UnsafeMutableRawPointer?)
```

## Parameters

- `observer`: The object to register for KVO notifications. The observer must implement the key-value observing method [`observeValue(forKeyPath:of:change:context:)`](observevalue(forkeypath_of_change_context_)~7195e1.md).
- `keyPath`: The key path, relative to the object receiving this message, of the property to observe. This value must not be `nil`.
- `options`: A combination of the `NSKeyValueObservingOptions` values that specifies what is included in observation notifications. For possible values, see [`NSKeyValueObservingOptions`](../../foundation/nskeyvalueobservingoptions.md).
- `context`: Arbitrary data that is passed to `observer` in [`observeValue(forKeyPath:of:change:context:)`](observevalue(forkeypath_of_change_context_)~7195e1.md).

## Discussion

Neither the object receiving this message, nor `observer`, are retained. An object that calls this method must also eventually call either the [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) or [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) method to unregister the observer when participating in KVO.

## See Also

### Registering for Observation

- [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) — Stops the observer object from receiving change notifications for the property specified by the key path relative to the object receiving this message.
- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Stops the observer object from receiving change notifications for the property specified by the key path relative to the object receiving this message, given the context.
