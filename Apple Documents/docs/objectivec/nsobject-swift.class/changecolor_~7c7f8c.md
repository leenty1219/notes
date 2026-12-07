---
title: "changeColor:"
path: /documentation/objectivec/nsobject-swift.class/changecolor:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/changecolor:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# changeColor:

*Instance Method*

Sent to the first responder when the user selects a color in an `NSColorPanel` object.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) changeColor:(id) sender;
```

## Parameters

- `sender`: The `NSColorPanel` sending the message.

## Discussion

When the user selects a color in an [`NSColorPanel`](../../appkit/nscolorpanel.md) object, the panel tries to call this method on the first responder. You can override this method in any responder that needs to respond to a color change.
