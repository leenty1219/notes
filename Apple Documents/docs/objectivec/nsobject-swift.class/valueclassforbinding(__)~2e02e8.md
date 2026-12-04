---
title: "valueClassForBinding(_:)"
path: /documentation/objectivec/nsobject-swift.class/valueclassforbinding(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/valueclassforbinding(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# valueClassForBinding(_:)

*Instance Method*

Returns the class of the value that will be returned for the specified binding.

**Availability:** macOS

```swift
func valueClassForBinding(_ binding: NSBindingName) -> AnyClass?
```

## Parameters

- `binding`: The name of a binding.

## Return Value

The class of the value that will be returned for `binding`.

## Discussion

This method is used by Interface Builder to determine the appropriate transformers for a binding.

Implementation of this method is optional.

## See Also

### Managing bindings

- [`bind(_:to:withKeyPath:options:)`](bind(__to_withkeypath_options_)~7bab6d.md) — Establishes a binding between a given property of the receiver and the property of a given object specified by a given key path.
- [`optionDescriptionsForBinding(_:)`](optiondescriptionsforbinding(__)~59d5bb.md) — Returns an array describing the options for the specified binding.
- [`infoForBinding(_:)`](infoforbinding(__)~4d05cb.md) — Returns a dictionary describing the receiver’s `binding`.
- [`NSBindingInfoKey`](../../appkit/nsbindinginfokey.md)
- [`unbind(_:)`](unbind(__)~6166f5.md) — Removes a given binding between the receiver and a controller.
- [`NSIsControllerMarker(_:)`](../../appkit/nsiscontrollermarker(__)~a9397e.md) — Tests whether a given object is special marker object used for indicating the state of a selection in relation to a key.
