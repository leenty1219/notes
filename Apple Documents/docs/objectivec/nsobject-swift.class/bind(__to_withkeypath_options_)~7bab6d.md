---
title: "bind(_:to:withKeyPath:options:)"
path: /documentation/objectivec/nsobject-swift.class/bind(_:to:withkeypath:options:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/bind(_:to:withkeypath:options:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# bind(_:to:withKeyPath:options:)

*Instance Method*

Establishes a binding between a given property of the receiver and the property of a given object specified by a given key path.

**Availability:** macOS

```swift
func bind(_ binding: NSBindingName, to observable: Any, withKeyPath keyPath: String, options: [NSBindingOption : Any]? = nil)
```

## Parameters

- `binding`: The key path for a property of the receiver previously exposed using the [`exposeBinding(_:)`](exposebinding(__)~026523.md) method.
- `observable`: The bound-to object.
- `keyPath`: A key path to a property reachable from `observableController`. The elements in the path must be key-value observing compliant (see [Key-Value Observing Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueObserving/KeyValueObserving.html#//apple_ref/doc/uid/10000177i)).
- `options`: A dictionary containing options for the binding, such as placeholder objects or an `NSValueTransformer` identifier as described in Constants. This value is optional—pass `nil` to specify no options.

## See Also

### Managing bindings

- [`valueClassForBinding(_:)`](valueclassforbinding(__)~2e02e8.md) — Returns the class of the value that will be returned for the specified binding.
- [`optionDescriptionsForBinding(_:)`](optiondescriptionsforbinding(__)~59d5bb.md) — Returns an array describing the options for the specified binding.
- [`infoForBinding(_:)`](infoforbinding(__)~4d05cb.md) — Returns a dictionary describing the receiver’s `binding`.
- [`NSBindingInfoKey`](../../appkit/nsbindinginfokey.md)
- [`unbind(_:)`](unbind(__)~6166f5.md) — Removes a given binding between the receiver and a controller.
- [`NSIsControllerMarker(_:)`](../../appkit/nsiscontrollermarker(__)~a9397e.md) — Tests whether a given object is special marker object used for indicating the state of a selection in relation to a key.
