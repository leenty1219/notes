---
title: "infoForBinding(_:)"
path: /documentation/objectivec/nsobject-swift.class/infoforbinding(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/infoforbinding(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# infoForBinding(_:)

*Instance Method*

Returns a dictionary describing the receiver’s `binding`.

**Availability:** macOS

```swift
func infoForBinding(_ binding: NSBindingName) -> [NSBindingInfoKey : Any]?
```

## Parameters

- `binding`: The name of a binding.

## Return Value

A dictionary with information about `binding`, or `nil` if the binding is not bound. The dictionary contains three key/value pairs: `NSObservedObjectKey`: object bound, `NSObservedKeyPathKey`: key path bound, `NSOptionsKey`: dictionary with the options and their values for the bindings.

## Discussion

This method is mostly for use by subclasses which want to analyze the existing bindings of an object.

## See Also

### Managing bindings

- [`valueClassForBinding(_:)`](valueclassforbinding(__)~2e02e8.md) — Returns the class of the value that will be returned for the specified binding.
- [`bind(_:to:withKeyPath:options:)`](bind(__to_withkeypath_options_)~7bab6d.md) — Establishes a binding between a given property of the receiver and the property of a given object specified by a given key path.
- [`optionDescriptionsForBinding(_:)`](optiondescriptionsforbinding(__)~59d5bb.md) — Returns an array describing the options for the specified binding.
- [`NSBindingInfoKey`](../../appkit/nsbindinginfokey.md)
- [`unbind(_:)`](unbind(__)~6166f5.md) — Removes a given binding between the receiver and a controller.
- [`NSIsControllerMarker(_:)`](../../appkit/nsiscontrollermarker(__)~a9397e.md) — Tests whether a given object is special marker object used for indicating the state of a selection in relation to a key.
