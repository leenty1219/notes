---
title: "certificatePanelShowHelp(_:)"
path: /documentation/objectivec/nsobject-swift.class/certificatepanelshowhelp(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/certificatepanelshowhelp(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# certificatePanelShowHelp(_:)

*Instance Method*

Implements custom help behavior for the modal panel.

**Availability:** macOS 10.4+

```swift
func certificatePanelShowHelp(_ sender: SFCertificatePanel!) -> Bool
```

## Parameters

- `sender`: The certificate panel for which to implement custom help.

## Discussion

You can use this delegate method to implement custom help if you call the [`setShowsHelp(_:)`](../../securityinterface/sfcertificatepanel/setshowshelp(__)~1f9d27.md) method to display a help button in the sheet or panel. If you are not implementing custom help, do not implement this method.

## See Also

### Related Documentation

- [`delegate`](../../appkit/nswindow/delegate.md) — The window’s delegate.
- [`setShowsHelp(_:)`](../../securityinterface/sfcertificatepanel/setshowshelp(__)~1f9d27.md) — Displays a Help button in the sheet or panel.
