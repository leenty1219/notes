---
title: "keyPath"
path: /documentation/objectivec/nsobject-swift.class/keyvalueobservingpublisher/keypath
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/keyvalueobservingpublisher/keypath
kind: property
module: Objective-C Runtime
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# keyPath

*Instance Property*

The key path, relative to the object receiving this message, of the property to publish.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
let keyPath: KeyPath<Subject, Value>
```

## See Also

### Inspecting KVO Publisher Properties

- [`object`](object.md) — The object that contains the property to publish.
- [`options`](options.md) — Options that determine which elements the publisher produces.
