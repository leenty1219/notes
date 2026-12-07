---
title: "ContactAccessButton.Style"
path: /documentation/contactsui/contactaccessbutton/style
url: https://developer.apple.com/documentation/contactsui/contactaccessbutton/style
kind: struct
module: Contacts UI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+"
---

# ContactAccessButton.Style

*Structure*

A type that customizes the style of a contact access button.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+

```swift
struct Style
```

## Overview

This type accounts for a contact access button’s visual traits like color and sizing of the contact image. Set the style of a contact access button with the [`contactAccessButtonStyle(_:)`](../../swiftui/view/contactaccessbuttonstyle(__)~bd1601.md) view modifier.

## Topics

### Creating a style instance

- [`init(imageTrailingEdgePadding:imageWidth:imageColor:)`](style/init(imagetrailingedgepadding_imagewidth_imagecolor_)~fddce6.md) — Creates a contact access button with the provided styling values.

### Working with common styles

- [`automatic`](style/automatic.md) — A style that provides the default system styling of a contact access button.
