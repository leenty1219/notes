---
title: "optionDescriptionsForBinding(_:)"
path: /documentation/objectivec/nsobject-swift.class/optiondescriptionsforbinding(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/optiondescriptionsforbinding(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.5+"
---

# optionDescriptionsForBinding(_:)

*Instance Method*

Returns an array describing the options for the specified binding.

**Availability:** macOS 10.5+

```swift
func optionDescriptionsForBinding(_ binding: NSBindingName) -> [NSAttributeDescription]
```

## Parameters

- `binding`: The name of a binding

## Return Value

Returns an array of [`NSAttributeDescription`](../../coredata/nsattributedescription.md) that describe the options for `binding`.

## Discussion

The [`NSAttributeDescription`](../../coredata/nsattributedescription.md) instances in the array are used by Interface Builder to build the options editor user interface of the bindings inspector.

- The option name displayed for the option in the bindings inspector is based on the value of the [`NSAttributeDescription`](../../coredata/nsattributedescription.md) method [`name`](../../coredata/nspropertydescription/name.md).
- The type of editor displayed for the option in the bindings inspector is based on the value of the  [`NSAttributeDescription`](../../coredata/nsattributedescription.md) method [`attributeType`](../../coredata/nsattributedescription/attributetype-swift.property.md).
- The default value displayed in the bindings inspector for the option is based on the value of the [`NSAttributeDescription`](../../coredata/nsattributedescription.md) method [`defaultValue`](../../coredata/nsattributedescription/defaultvalue.md).

## See Also

### Managing bindings

- [`valueClassForBinding(_:)`](valueclassforbinding(__)~2e02e8.md) — Returns the class of the value that will be returned for the specified binding.
- [`bind(_:to:withKeyPath:options:)`](bind(__to_withkeypath_options_)~7bab6d.md) — Establishes a binding between a given property of the receiver and the property of a given object specified by a given key path.
- [`infoForBinding(_:)`](infoforbinding(__)~4d05cb.md) — Returns a dictionary describing the receiver’s `binding`.
- [`NSBindingInfoKey`](../../appkit/nsbindinginfokey.md)
- [`unbind(_:)`](unbind(__)~6166f5.md) — Removes a given binding between the receiver and a controller.
- [`NSIsControllerMarker(_:)`](../../appkit/nsiscontrollermarker(__)~a9397e.md) — Tests whether a given object is special marker object used for indicating the state of a selection in relation to a key.
