---
title: "setEnabled(_:withBadgeText:)"
path: /documentation/safariservices/sfsafaritoolbaritem/setenabled(_:withbadgetext:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritoolbaritem/setenabled(_:withbadgetext:)
kind: method
module: Safari Services
platforms: "macOS 10.12+ (deprecated 10.13)"
---

# setEnabled(_:withBadgeText:)

*Instance Method*

Sets the enabled state and the badge text for the toolbar item.

**Availability:** macOS 10.12+ (deprecated 10.13)

```swift
func setEnabled(_ enabled: Bool, withBadgeText badgeText: String?)
```

## Parameters

- `enabled`: [`true`](../../swift/true.md) to enable the toolbar item; otherwise [`false`](../../swift/false.md).
- `badgeText`: String to display on the badge. Pass `nil` to remove the badge.

## Discussion

The badge text is visible even when the toolbar item is disabled.

## See Also

### Controlling Toolbar Items

- [`setBadgeText(_:)`](setbadgetext(__)~a209c2.md) — Sets the badge text for the toolbar item.
- [`setEnabled(_:)`](setenabled(__)~75fa43.md) — Sets whether the toolbar item is enabled.
- [`setImage(_:)`](setimage(__)~2918c0.md) — Sets the image displayed in the toolbar button.
- [`setLabel(_:)`](setlabel(__)~3a52a4.md)
