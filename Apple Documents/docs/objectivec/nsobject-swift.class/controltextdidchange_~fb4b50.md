---
title: "controlTextDidChange:"
path: /documentation/objectivec/nsobject-swift.class/controltextdidchange:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/controltextdidchange:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# controlTextDidChange:

*Instance Method*

Sent when the text in the receiving control changes.

**Availability:** macOS 10.0+ (deprecated 11.0)

```occ
- (void) controlTextDidChange:(NSNotification *) obj;
```

## Parameters

- `obj`: The notification object. The name of the notification is always [`textDidChangeNotification`](../../appkit/nscontrol/textdidchangenotification.md).

## Discussion

This method is invoked when text in a control such as a text field or form changes. The control posts a [`textDidChangeNotification`](../../appkit/nscontrol/textdidchangenotification.md) notification, and if the control’s delegate implements this method, it is automatically registered to receive the notification. Use the key `@"NSFieldEditor"` to obtain the field editor from the `userInfo` dictionary of the notification object.
