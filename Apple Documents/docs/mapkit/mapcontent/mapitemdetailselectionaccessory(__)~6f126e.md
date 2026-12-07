---
title: "mapItemDetailSelectionAccessory(_:)"
path: /documentation/mapkit/mapcontent/mapitemdetailselectionaccessory(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/mapitemdetailselectionaccessory(_:)
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# mapItemDetailSelectionAccessory(_:)

*Instance Method*

Specifies the selection accessory to display for the selected map item content.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
@MainActor @preconcurrency func mapItemDetailSelectionAccessory(_ style: MapItemDetailSelectionAccessoryStyle? = .automatic) -> some MapContent

```

## Parameters

- `style`: The map item detail selection accessory style. If `nil`, no selection accessory appears.

## See Also

### Place information

- [`MapItemDetailSelectionAccessoryStyle`](../mapitemdetailselectionaccessorystyle.md) — The map item detail selection accessory style.
- [`mapFeatureSelectionAccessory(_:)`](../../swiftui/view/mapfeatureselectionaccessory(__)~57f8bf.md) — Specifies the selection accessory to display for a `MapFeature`
- [`callout(_:)`](../mapitemdetailselectionaccessorystyle/callout(__)~d4d0e5.md) — Presents the accessory as an annotation callout on the map.
- [`mapItemDetailPopover(isPresented:item:displaysMap:attachmentAnchor:)`](../../swiftui/view/mapitemdetailpopover(ispresented_item_displaysmap_attachmentanchor_)~8a0e88.md) — Presents a map item detail popover.
- [`mapItemDetailPopover(isPresented:item:displaysMap:attachmentAnchor:arrowEdge:)`](../../swiftui/view/mapitemdetailpopover(ispresented_item_displaysmap_attachmentanchor_arrowedge_)~104d16.md) — Presents a map item detail popover.
- [`mapItemDetailPopover(item:displaysMap:attachmentAnchor:)`](../../swiftui/view/mapitemdetailpopover(item_displaysmap_attachmentanchor_)~b4d6df.md) — Presents a map item detail popover.
- [`mapItemDetailPopover(item:displaysMap:attachmentAnchor:arrowEdge:)`](../../swiftui/view/mapitemdetailpopover(item_displaysmap_attachmentanchor_arrowedge_)~57cb3c.md) — Presents a map item detail popover.
- [`mapItemDetailSheet(isPresented:item:displaysMap:)`](../../swiftui/view/mapitemdetailsheet(ispresented_item_displaysmap_)~e4dde0.md) — Presents a map item detail sheet.
- [`mapItemDetailSheet(item:displaysMap:)`](../../swiftui/view/mapitemdetailsheet(item_displaysmap_)~e5b715.md) — Presents a map item detail sheet.
