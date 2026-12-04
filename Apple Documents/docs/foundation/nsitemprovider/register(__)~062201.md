---
title: "register(_:)"
path: /documentation/foundation/nsitemprovider/register(_:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/register(_:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# register(_:)

*Instance Method*

Adds representations of a specified transferable type to an item provider.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func register<T>(_ transferable: @autoclosure @escaping @Sendable () -> T) where T : Transferable
```

## See Also

### Registering objects

- [`registerObject(_:visibility:)`](registerobject(__visibility_)~0e2cff.md) — Adds representations of a specified object to an item provider, based on the object’s implementation of the item provider writing protocol, and adhering to a visibility specification.
- [`registerObject(ofClass:visibility:loadHandler:)`](registerobject(ofclass_visibility_loadhandler_)-9sndn~6b7824.md) — Lazily adds representations of a specified object class to an item provider, based on the object’s implementation of the item provider writing protocol, and adhering to a visibility specification.
- [`registerObject(ofClass:visibility:loadHandler:)`](registerobject(ofclass_visibility_loadhandler_)-133rx~c75d4b.md) — Lazily adds representations of a specified object type to an item provider, based on the object’s implementation of the item provider writing protocol, and adhering to a visibility specification.
