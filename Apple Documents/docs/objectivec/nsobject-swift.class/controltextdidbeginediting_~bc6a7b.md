---
title: "controlTextDidBeginEditing:"
path: /documentation/objectivec/nsobject-swift.class/controltextdidbeginediting:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/controltextdidbeginediting:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# controlTextDidBeginEditing:

*Instance Method*

Sent when a control with editable text begins an editing session.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) controlTextDidBeginEditing:(NSNotification *) obj;
```

## Parameters

- `obj`: The notification object. The name of the notification is always [`textDidBeginEditingNotification`](../../appkit/nscontrol/textdidbegineditingnotification.md).

## Discussion

This method is invoked when the user begins editing text in a control such as a text field or a form field. The control posts a [`textDidBeginEditingNotification`](../../appkit/nscontrol/textdidbegineditingnotification.md) notification, and if the control’s delegate implements this method, it is automatically registered to receive the notification. Use the key `@"NSFieldEditor"` to obtain the field editor from the `userInfo` dictionary of the notification object.

See [`controlTextDidEndEditing:`](controltextdidendediting_~70f6c7.md) for an explanation of why you may not always get one invocation of [`controlTextDidBeginEditing:`](controltextdidbeginediting_~bc6a7b.md) for each invocation of [`controlTextDidEndEditing:`](controltextdidendediting_~70f6c7.md).
