---
title: "exposedBindings"
path: /documentation/objectivec/nsobject-swift.class/exposedbindings
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/exposedbindings
kind: property
module: Objective-C Runtime
platforms: "macOS"
---

# exposedBindings

*Instance Property*

Returns an array containing the bindings exposed by the receiver.

**Availability:** macOS

```swift
var exposedBindings: [NSBindingName] { get }
```

## Return Value

An array containing the bindings exposed by the receiver.

## Discussion

A subclass can override this method to remove bindings that are exposed by a superclass that are not appropriate for the subclass.

## See Also

### Exposing bindings

- [`exposeBinding(_:)`](exposebinding(__)~026523.md) — Exposes the specified `binding`, advertising its availability.
