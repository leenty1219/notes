---
title: "removeObserver(_:forKeyPath:)"
path: /documentation/objectivec/nsobject-swift.class/removeobserver(_:forkeypath:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/removeobserver(_:forkeypath:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# removeObserver(_:forKeyPath:)

*Instance Method*

Stops the observer object from receiving change notifications for the property specified by the key path relative to the object receiving this message.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func removeObserver(_ observer: NSObject, forKeyPath keyPath: String)
```

## Parameters

- `observer`: The object to remove as an observer.
- `keyPath`: A key-path, relative to the object receiving this message, for which `observer` is registered to receive KVO change notifications.

## Discussion

It is an error to call [`removeObserver(_:forKeyPath:)`](removeobserver(__forkeypath_)~1f2c25.md) for an `object` that has not previously been registered as an observer.

Be sure to invoke this method (or [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md)) before any object specified in [`addObserver(_:forKeyPath:options:context:)`](addobserver(__forkeypath_options_context_)~f8b213.md) is deallocated.

## See Also

### Registering for Observation

- [`addObserver(_:forKeyPath:options:context:)`](addobserver(__forkeypath_options_context_)~f8b213.md) — Registers the observer object to receive KVO notifications for the key path relative to the object receiving this message.
- [`removeObserver(_:forKeyPath:context:)`](removeobserver(__forkeypath_context_)~a12129.md) — Stops the observer object from receiving change notifications for the property specified by the key path relative to the object receiving this message, given the context.
