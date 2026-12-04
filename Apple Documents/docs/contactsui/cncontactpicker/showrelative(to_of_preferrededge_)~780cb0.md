---
title: "showRelative(to:of:preferredEdge:)"
path: /documentation/contactsui/cncontactpicker/showrelative(to:of:preferrededge:)
url: https://developer.apple.com/documentation/contactsui/cncontactpicker/showrelative(to:of:preferrededge:)
kind: method
module: Contacts UI
platforms: "macOS 10.11+"
---

# showRelative(to:of:preferredEdge:)

*Instance Method*

Shows the picker popover anchored to the specified view.

**Availability:** macOS 10.11+

```swift
func showRelative(to positioningRect: NSRect, of positioningView: NSView, preferredEdge: NSRectEdge)
```

## Parameters

- `positioningRect`: The content size of the popover.
- `positioningView`: The view to which the popover should be positioned.
- `preferredEdge`: The edge to which the popover should be anchored to.

## See Also

### Related Documentation

- [`NSPopover`](../../appkit/nspopover.md) — A means to display additional content related to existing content on the screen.
