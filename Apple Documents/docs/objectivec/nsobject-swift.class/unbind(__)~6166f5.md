---
title: "unbind(_:)"
path: /documentation/objectivec/nsobject-swift.class/unbind(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/unbind(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# unbind(_:)

*Instance Method*

Removes a given binding between the receiver and a controller.

**Availability:** macOS

```swift
func unbind(_ binding: NSBindingName)
```

## Parameters

- `binding`: The name of a binding.

## See Also

### Managing bindings

- [`valueClassForBinding(_:)`](valueclassforbinding(__)~2e02e8.md) — Returns the class of the value that will be returned for the specified binding.
- [`bind(_:to:withKeyPath:options:)`](bind(__to_withkeypath_options_)~7bab6d.md) — Establishes a binding between a given property of the receiver and the property of a given object specified by a given key path.
- [`optionDescriptionsForBinding(_:)`](optiondescriptionsforbinding(__)~59d5bb.md) — Returns an array describing the options for the specified binding.
- [`infoForBinding(_:)`](infoforbinding(__)~4d05cb.md) — Returns a dictionary describing the receiver’s `binding`.
- [`NSBindingInfoKey`](../../appkit/nsbindinginfokey.md)
- [`NSIsControllerMarker(_:)`](../../appkit/nsiscontrollermarker(__)~a9397e.md) — Tests whether a given object is special marker object used for indicating the state of a selection in relation to a key.
