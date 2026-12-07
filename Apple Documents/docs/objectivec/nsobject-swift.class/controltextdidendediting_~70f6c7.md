---
title: "controlTextDidEndEditing:"
path: /documentation/objectivec/nsobject-swift.class/controltextdidendediting:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/controltextdidendediting:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# controlTextDidEndEditing:

*Instance Method*

Sent when a control with editable text ends an editing session.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) controlTextDidEndEditing:(NSNotification *) obj;
```

## Parameters

- `obj`: The notification object. The name of the notification is always [`textDidEndEditingNotification`](../../appkit/nscontrol/textdidendeditingnotification.md).

## Discussion

This method is invoked when the user stops editing text in a control such as a text field or form. The control posts a [`textDidEndEditingNotification`](../../appkit/nscontrol/textdidendeditingnotification.md) notification, and if the control’s delegate implements this method, it is automatically registered to receive the notification. Use the key `@"NSFieldEditor"` to obtain the field editor from the `userInfo` dictionary of the notification object.

> **Warning**
>
>  In some cases, such as when editing within an instance of `NSOutlineView`, this method may be invoked without a previous invocation of [`controlTextDidBeginEditing:`](controltextdidbeginediting_~bc6a7b.md). You will only get the `controlTextDidBeginEditing:` notification if the user actually types something, but you can get the `controlTextDidEndEditing:` notification if the user just double-clicks the field and then clicks outside the field, without typing.
