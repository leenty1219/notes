---
title: "setImage(_:)"
path: /documentation/safariservices/sfsafaritoolbaritem/setimage(_:)
url: https://developer.apple.com/documentation/safariservices/sfsafaritoolbaritem/setimage(_:)
kind: method
module: Safari Services
platforms: "macOS 10.12.4+"
---

# setImage(_:)

*Instance Method*

Sets the image displayed in the toolbar button.

**Availability:** macOS 10.12.4+

```swift
func setImage(_ image: NSImage?)
```

## Parameters

- `image`: The image to display in the toolbar button.

## Mentioned in

- [Adjusting settings for a toolbar item](../adjusting-settings-for-a-toolbar-item.md)

## Discussion

Pass nil to use the image specified in the `Info.plist` file.

## See Also

### Controlling Toolbar Items

- [`setEnabled(_:withBadgeText:)`](setenabled(__withbadgetext_)~c5d224.md) — Sets the enabled state and the badge text for the toolbar item. *(deprecated)*
- [`setBadgeText(_:)`](setbadgetext(__)~a209c2.md) — Sets the badge text for the toolbar item.
- [`setEnabled(_:)`](setenabled(__)~75fa43.md) — Sets whether the toolbar item is enabled.
- [`setLabel(_:)`](setlabel(__)~3a52a4.md)
