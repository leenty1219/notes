---
title: "chooseIdentityPanelShowHelp(_:)"
path: /documentation/objectivec/nsobject-swift.class/chooseidentitypanelshowhelp(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/chooseidentitypanelshowhelp(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# chooseIdentityPanelShowHelp(_:)

*Instance Method*

Implements custom help behavior for the modal panel.

**Availability:** macOS 10.4+

```swift
func chooseIdentityPanelShowHelp(_ sender: SFChooseIdentityPanel!) -> Bool
```

## Parameters

- `sender`: The choose identity panel for which to implement custom help.

## Discussion

You can use this delegate method to implement custom help if you call the [`setShowsHelp(_:)`](../../securityinterface/sfchooseidentitypanel/setshowshelp(__)~1f9d27.md) method to display a help button in the sheet or panel. If you are not implementing custom help, do not implement this method.

## See Also

### Related Documentation

- [`setShowsHelp(_:)`](../../securityinterface/sfchooseidentitypanel/setshowshelp(__)~1f9d27.md) — Displays a Help button in the sheet or panel.
- [`delegate`](../../appkit/nswindow/delegate.md) — The window’s delegate.
