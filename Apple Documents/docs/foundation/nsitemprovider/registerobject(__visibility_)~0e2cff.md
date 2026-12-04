---
title: "registerObject(_:visibility:)"
path: /documentation/foundation/nsitemprovider/registerobject(_:visibility:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registerobject(_:visibility:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# registerObject(_:visibility:)

*Instance Method*

Adds representations of a specified object to an item provider, based on the object’s implementation of the item provider writing protocol, and adhering to a visibility specification.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func registerObject(_ object: any NSItemProviderWriting, visibility: NSItemProviderRepresentationVisibility)
```

## Discussion

If a representation for a given UTI is already registered, it is preserved (specifically, duplicate representations are ignored).

## See Also

### Registering objects

- [`registerObject(ofClass:visibility:loadHandler:)`](registerobject(ofclass_visibility_loadhandler_)-9sndn~6b7824.md) — Lazily adds representations of a specified object class to an item provider, based on the object’s implementation of the item provider writing protocol, and adhering to a visibility specification.
- [`registerObject(ofClass:visibility:loadHandler:)`](registerobject(ofclass_visibility_loadhandler_)-133rx~c75d4b.md) — Lazily adds representations of a specified object type to an item provider, based on the object’s implementation of the item provider writing protocol, and adhering to a visibility specification.
- [`register(_:)`](register(__)~062201.md) — Adds representations of a specified transferable type to an item provider.
