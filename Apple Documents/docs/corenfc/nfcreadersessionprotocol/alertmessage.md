---
title: "alertMessage"
path: /documentation/corenfc/nfcreadersessionprotocol/alertmessage
url: https://developer.apple.com/documentation/corenfc/nfcreadersessionprotocol/alertmessage
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# alertMessage

*Instance Property*

A custom description that helps users understand how they can use NFC reader mode in your app.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var alertMessage: String { get set }
```

## Discussion

Before you call [`begin()`](begin().md), use this property to supply a string that provides more context about how your app uses NFC reader mode. For example, you might tell users “Hold your iPhone near the item to learn more about it.” When tag scanning begins, your text is displayed to users in an alert. Note that the [`alertMessage`](alertmessage.md) string is different from the purpose string you supply for the [NFCReaderUsageDescription](https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/CocoaKeys.html#//apple_ref/doc/uid/TP40009251-SW74) key in your `Info.plist` file.

If you configure your NFC NDEF reader session to read multiple tags, you can update [`alertMessage`](alertmessage.md) to display different information after each tag is read (you can update this string in any thread context while the reader session remains valid).

## See Also

### Managing a Reader Session

- [`begin()`](begin().md) — Starts the reader session.
- [`invalidate()`](invalidate().md) — Closes the reader session, which prevents it from being reused.
- [`invalidate(errorMessage:)`](invalidate(errormessage_)~967aee.md) — Closes the reader session and displays an error message to the user.
- [`begin()`](begin().md) — Starts the reader session.
- [`invalidate()`](invalidate().md) — Closes the reader session, which prevents it from being reused.
- [`invalidate(errorMessage:)`](invalidate(errormessage_)~967aee.md) — Closes the reader session and displays an error message to the user.
