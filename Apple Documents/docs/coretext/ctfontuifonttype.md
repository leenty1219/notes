---
title: "CTFontUIFontType"
path: /documentation/coretext/ctfontuifonttype
url: https://developer.apple.com/documentation/coretext/ctfontuifonttype
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontUIFontType

*Enumeration*

Constants that represent the specific user-interface purpose to specify for font creation.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFontUIFontType
```

## Overview

Use these constants with the [`CTFontCreateUIFontForLanguage(_:_:_:)`](ctfontcreateuifontforlanguage(______)~1ce529.md) function to indicate the intended user interface use of the font reference to be created.

## Topics

### Constants

- [`CTFontUIFontType.none`](ctfontuifonttype/none.md) — The user-interface font type isn’t specified.
- [`CTFontUIFontType.user`](ctfontuifonttype/user.md) — The default font for documents and other text whose font the user can typically change.
- [`CTFontUIFontType.userFixedPitch`](ctfontuifonttype/userfixedpitch.md) — The default font for documents and other text under the user’s control when that font is fixed-pitch.
- [`CTFontUIFontType.system`](ctfontuifonttype/system.md) — The system font for standard user-interface items, such as button labels and menu items.
- [`CTFontUIFontType.emphasizedSystem`](ctfontuifonttype/emphasizedsystem.md) — The system font for emphasis in alerts.
- [`CTFontUIFontType.smallSystem`](ctfontuifonttype/smallsystem.md) — The standard small system font for informative text in alerts, column headings in lists, help tags, and small controls.
- [`CTFontUIFontType.smallEmphasizedSystem`](ctfontuifonttype/smallemphasizedsystem.md) — The small system font for emphasis.
- [`CTFontUIFontType.miniSystem`](ctfontuifonttype/minisystem.md) — The standard miniature system font for mini controls and utility window labels and text.
- [`CTFontUIFontType.miniEmphasizedSystem`](ctfontuifonttype/miniemphasizedsystem.md) — The miniature system font for emphasis.
- [`CTFontUIFontType.views`](ctfontuifonttype/views.md) — The default view font for text in lists and tables.
- [`CTFontUIFontType.application`](ctfontuifonttype/application.md) — The default font for text documents.
- [`CTFontUIFontType.label`](ctfontuifonttype/label.md) — The font for labels and tick marks on full-size sliders.
- [`CTFontUIFontType.menuTitle`](ctfontuifonttype/menutitle.md) — The font for menu titles.
- [`CTFontUIFontType.menuItem`](ctfontuifonttype/menuitem.md) — The font for menu items.
- [`CTFontUIFontType.menuItemMark`](ctfontuifonttype/menuitemmark.md) — The font to draw menu-item marks.
- [`CTFontUIFontType.menuItemCmdKey`](ctfontuifonttype/menuitemcmdkey.md) — The font for menu-item command-key equivalents.
- [`CTFontUIFontType.windowTitle`](ctfontuifonttype/windowtitle.md) — The font for window titles.
- [`CTFontUIFontType.pushButton`](ctfontuifonttype/pushbutton.md) — The font for a push button, a rounded rectangular button with a text label on it.
- [`CTFontUIFontType.utilityWindowTitle`](ctfontuifonttype/utilitywindowtitle.md) — The font for utility window titles.
- [`CTFontUIFontType.alertHeader`](ctfontuifonttype/alertheader.md) — The font for alert headers.
- [`CTFontUIFontType.systemDetail`](ctfontuifonttype/systemdetail.md) — The standard system font for details.
- [`CTFontUIFontType.emphasizedSystemDetail`](ctfontuifonttype/emphasizedsystemdetail.md) — The system font for emphasis in details.
- [`CTFontUIFontType.toolbar`](ctfontuifonttype/toolbar.md) — The font used for labels of toolbar items.
- [`CTFontUIFontType.smallToolbar`](ctfontuifonttype/smalltoolbar.md) — The small font for labels of toolbar items.
- [`CTFontUIFontType.message`](ctfontuifonttype/message.md) — The font for standard interface items, such as button labels and menu items.
- [`CTFontUIFontType.palette`](ctfontuifonttype/palette.md) — The font in tool palettes.
- [`CTFontUIFontType.toolTip`](ctfontuifonttype/tooltip.md) — The font for tool tips.
- [`CTFontUIFontType.controlContent`](ctfontuifonttype/controlcontent.md) — The font for contents of user-interface controls.

### Deprecated

- [`kCTFontNoFontType`](ctfontuifonttype/kctfontnofonttype.md) — The user-interface font type isn’t specified. *(deprecated)*
- [`kCTFontUserFontType`](ctfontuifonttype/kctfontuserfonttype.md) — The font used by default for documents and other text under the user’s control. *(deprecated)*
- [`kCTFontUserFixedPitchFontType`](ctfontuifonttype/kctfontuserfixedpitchfonttype.md) — The font used by default for documents and other text under the user’s control when that font is fixed-pitch. *(deprecated)*
- [`kCTFontSystemFontType`](ctfontuifonttype/kctfontsystemfonttype.md) — The system font used for standard user-interface items, such as button labels and menu items. *(deprecated)*
- [`kCTFontEmphasizedSystemFontType`](ctfontuifonttype/kctfontemphasizedsystemfonttype.md) — The system font used for emphasis in alerts. *(deprecated)*
- [`kCTFontSmallSystemFontType`](ctfontuifonttype/kctfontsmallsystemfonttype.md) — The standard small system font used for informative text in alerts, column headings in lists, help tags, and small controls. *(deprecated)*
- [`kCTFontSmallEmphasizedSystemFontType`](ctfontuifonttype/kctfontsmallemphasizedsystemfonttype.md) — The small system font used for emphasis. *(deprecated)*
- [`kCTFontMiniSystemFontType`](ctfontuifonttype/kctfontminisystemfonttype.md) — The standard miniature system font used for mini controls and utility window labels and text. *(deprecated)*
- [`kCTFontMiniEmphasizedSystemFontType`](ctfontuifonttype/kctfontminiemphasizedsystemfonttype.md) — The miniature system font used for emphasis. *(deprecated)*
- [`kCTFontViewsFontType`](ctfontuifonttype/kctfontviewsfonttype.md) — The view font used as the default font of text in lists and tables. *(deprecated)*
- [`kCTFontApplicationFontType`](ctfontuifonttype/kctfontapplicationfonttype.md) — The default font for text documents. *(deprecated)*
- [`kCTFontLabelFontType`](ctfontuifonttype/kctfontlabelfonttype.md) — The font used for labels and tick marks on full-size sliders. *(deprecated)*
- [`kCTFontMenuTitleFontType`](ctfontuifonttype/kctfontmenutitlefonttype.md) — The font used for menu titles. *(deprecated)*
- [`kCTFontMenuItemFontType`](ctfontuifonttype/kctfontmenuitemfonttype.md) — The font used for menu items. *(deprecated)*
- [`kCTFontMenuItemMarkFontType`](ctfontuifonttype/kctfontmenuitemmarkfonttype.md) — The font used to draw menu-item marks. *(deprecated)*
- [`kCTFontMenuItemCmdKeyFontType`](ctfontuifonttype/kctfontmenuitemcmdkeyfonttype.md) — The font used for menu-item command-key equivalents. *(deprecated)*
- [`kCTFontWindowTitleFontType`](ctfontuifonttype/kctfontwindowtitlefonttype.md) — The font used for window titles. *(deprecated)*
- [`kCTFontPushButtonFontType`](ctfontuifonttype/kctfontpushbuttonfonttype.md) — The font used for a push button, a rounded rectangular button with a text label on it. *(deprecated)*
- [`kCTFontUtilityWindowTitleFontType`](ctfontuifonttype/kctfontutilitywindowtitlefonttype.md) — The font used for utility window titles. *(deprecated)*
- [`kCTFontAlertHeaderFontType`](ctfontuifonttype/kctfontalertheaderfonttype.md) — The font used for alert headers. *(deprecated)*
- [`kCTFontSystemDetailFontType`](ctfontuifonttype/kctfontsystemdetailfonttype.md) — The standard system font used for details. *(deprecated)*
- [`kCTFontEmphasizedSystemDetailFontType`](ctfontuifonttype/kctfontemphasizedsystemdetailfonttype.md) — The system font used for emphasis in details. *(deprecated)*
- [`kCTFontToolbarFontType`](ctfontuifonttype/kctfonttoolbarfonttype.md) — The font used for labels of toolbar items. *(deprecated)*
- [`kCTFontSmallToolbarFontType`](ctfontuifonttype/kctfontsmalltoolbarfonttype.md) — The small font used for labels of toolbar items. *(deprecated)*
- [`kCTFontMessageFontType`](ctfontuifonttype/kctfontmessagefonttype.md) — The font used for standard interface items, such as button labels and menu items. *(deprecated)*
- [`kCTFontPaletteFontType`](ctfontuifonttype/kctfontpalettefonttype.md) — The font used in tool palettes. *(deprecated)*
- [`kCTFontToolTipFontType`](ctfontuifonttype/kctfonttooltipfonttype.md) — The font used for tool tips. *(deprecated)*
- [`kCTFontControlContentFontType`](ctfontuifonttype/kctfontcontrolcontentfonttype.md) — The font used for contents of user-interface controls. *(deprecated)*

### Initializers

- [`init(rawValue:)`](ctfontuifonttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`CTFontTableTag`](ctfonttabletag.md) — Font table tags provide access to font table data.
- [`CTFontTableOptions`](ctfonttableoptions.md) — Constants that describe font table options.
- [`CTFontOptions`](ctfontoptions.md) — Options for font creation and descriptor matching.
