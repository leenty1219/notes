---
title: "objectDidEndEditing:"
path: /documentation/objectivec/nsobject-swift.class/objectdidendediting:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/objectdidendediting:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# objectDidEndEditing:

*Instance Method*

This message should be sent to the receiver when `editor` has finished editing a property belonging to the receiver.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) objectDidEndEditing:(id<NSEditor>) editor;
```

## See Also

### Related Documentation

- [`objectDidBeginEditing:`](objectdidbeginediting_~1f63d2.md) — This message should be sent to the receiver when `editor` has uncommitted changes that can affect the receiver. *(deprecated)*
