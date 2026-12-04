---
title: "didChange()"
path: /documentation/objectivec/nsobject-swift.class/keyvalueobservingpublisher/didchange()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/keyvalueobservingpublisher/didchange()
kind: method
module: Objective-C Runtime
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# didChange()

*Instance Method*

Returns a publisher that emits values when a KVO-compliant property changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
func didChange() -> Publishers.Map<NSObject.KeyValueObservingPublisher<Subject, Value>, Void>
```

## Return Value

A key-value observing publisher.
