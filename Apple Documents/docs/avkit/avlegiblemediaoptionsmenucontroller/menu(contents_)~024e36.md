---
title: "menu(contents:)"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/menu(contents:)
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/menu(contents:)
kind: method
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# menu(contents:)

*Instance Method*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
func menu(contents: AVLegibleMediaOptionsMenuController.MenuContents = []) -> UIMenu?
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
func menu(contents: AVLegibleMediaOptionsMenuController.MenuContents = []) -> NSMenu?
```
*Platforms: macOS*

## Parameters

- `contents`: A set of values from the AVLegibleMediaOptionsMenuContents

## Return Value

A NSMenu ready to be presented by the client, or nil if the menu cannot be built

## Discussion

Builds a legible options menu using the specified contents.

Returns nil if the requested menu type cannot be built due to missing content (e.g., requesting track selection without a player).

## See Also

### Managing the menu

- [`menuState`](menustate.md)
- [`AVLegibleMediaOptionsMenuController.MenuContents`](menucontents.md)
- [`AVLegibleMediaOptionsMenuState`](../avlegiblemediaoptionsmenustate.md)
- [`AVLegibleMediaOptionsMenuController.StateChangeReason`](statechangereason.md)
