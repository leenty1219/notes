---
title: "objectDidBeginEditing:"
path: /documentation/objectivec/nsobject-swift.class/objectdidbeginediting:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/objectdidbeginediting:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# objectDidBeginEditing:

*Instance Method*

This message should be sent to the receiver when `editor` has uncommitted changes that can affect the receiver.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) objectDidBeginEditing:(id<NSEditor>) editor;
```

## See Also

### Related Documentation

- [Cocoa Bindings Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CocoaBindings/CocoaBindings.html#//apple_ref/doc/uid/10000167i)
- [`objectDidEndEditing:`](objectdidendediting_~830f11.md) — This message should be sent to the receiver when `editor` has finished editing a property belonging to the receiver. *(deprecated)*
