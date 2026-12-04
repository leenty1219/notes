---
title: "setBadgeText(_:)"
path: /documentation/safariservices/sfsafaritoolbaritem/setbadgetext(_:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritoolbaritem/setbadgetext(_:)
kind: method
module: Safari Services
platforms: "macOS 10.12.4+"
---

# setBadgeText(_:)

*Instance Method*

Sets the badge text for the toolbar item.

**Availability:** macOS 10.12.4+

```swift
func setBadgeText(_ badgeText: String?)
```

## Parameters

- `badgeText`: String to display on the badge. Pass `nil` to remove the badge.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## See Also

### Controlling Toolbar Items

- [`setEnabled(_:withBadgeText:)`](setenabled(__withbadgetext_)~c5d224.md) — Sets the enabled state and the badge text for the toolbar item. *(deprecated)*
- [`setEnabled(_:)`](setenabled(__)~75fa43.md) — Sets whether the toolbar item is enabled.
- [`setImage(_:)`](setimage(__)~2918c0.md) — Sets the image displayed in the toolbar button.
- [`setLabel(_:)`](setlabel(__)~3a52a4.md)
