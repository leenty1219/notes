---
title: "init(imageTrailingEdgePadding:imageWidth:imageColor:)"
path: /documentation/contactsui/contactaccessbutton/style/init(imagetrailingedgepadding:imagewidth:imagecolor:)
url: https://developer.apple.com/documentation/contactsui/contactaccessbutton/style/init(imagetrailingedgepadding:imagewidth:imagecolor:)
kind: init
module: Contacts UI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+"
---

# init(imageTrailingEdgePadding:imageWidth:imageColor:)

*Initializer*

Creates a contact access button with the provided styling values.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+

```swift
init(imageTrailingEdgePadding: CGFloat? = nil, imageWidth: CGFloat? = nil, imageColor: Color? = nil)
```

## Parameters

- `imageTrailingEdgePadding`: The trailing spacing between contact image and text fields. If `nil`, the style uses a default value.
- `imageWidth`: The contact image width, in points. If `nil`, the style uses a default value.
- `imageColor`: The color of the avatar badge to use, when a person in the contacts list doesn’t have a photo assigned. For design guidance, see Human Interface Guidelines > Color > [Specifications](https://developer.apple.com/design/human-interface-guidelines/color#Specifications). Defaults to [`gray`](../../../swiftui/color/gray.md).
