---
title: "exposeBinding(_:)"
path: /documentation/objectivec/nsobject-swift.class/exposebinding(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/exposebinding(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# exposeBinding(_:)

*Type Method*

Exposes the specified `binding`, advertising its availability.

**Availability:** macOS

```swift
class func exposeBinding(_ binding: NSBindingName)
```

## Parameters

- `binding`: The key path for the property to be exposed.

## Discussion

The bound property will be accessed using key-value-coding compliant methods. This method is typically invoked in the class’s `initialize` implementation.

Bindings exposed using `exposeBinding` will be exposed automatically in [`exposedBindings`](exposedbindings.md) unless that method explicitly filters them out, for example in subclasses.

## See Also

### Exposing bindings

- [`exposedBindings`](exposedbindings.md) — Returns an array containing the bindings exposed by the receiver.
