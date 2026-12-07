---
title: "MapItemDetailSelectionAccessoryStyle"
path: /documentation/mapkit/mapitemdetailselectionaccessorystyle
url: https://developer.apple.com/documentation/mapkit/mapitemdetailselectionaccessorystyle
kind: struct
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# MapItemDetailSelectionAccessoryStyle

*Structure*

The map item detail selection accessory style.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
struct MapItemDetailSelectionAccessoryStyle
```

## Topics

### Accessory styles

- [`automatic`](mapitemdetailselectionaccessorystyle/automatic.md) — A value that allows the framework to choose an appropriate callout style automatically.
- [`callout`](mapitemdetailselectionaccessorystyle/callout.md) — The accessory, shown as an annotation callout on the map.
- [`caption`](mapitemdetailselectionaccessorystyle/caption.md) — An “Open in Apple Maps” link below the content’s label.
- [`sheet`](mapitemdetailselectionaccessorystyle/sheet.md) — The map item detail sheet.

### Callout styles

- [`MapItemDetailSelectionAccessoryStyle.CalloutStyle`](mapitemdetailselectionaccessorystyle/calloutstyle.md) — The style to use for callout content.
- [`automatic`](mapitemdetailselectionaccessorystyle/calloutstyle/automatic.md) — A value that allows the framework to choose an appropriate callout style automatically.
- [`compact`](mapitemdetailselectionaccessorystyle/calloutstyle/compact.md) — A compact, space-saving callout style.
- [`full`](mapitemdetailselectionaccessorystyle/calloutstyle/full.md) — A rich, detailed callout style that is suitable for large map views.

### Type Methods

- [`callout(_:)`](mapitemdetailselectionaccessorystyle/callout(__)~d4d0e5.md) — Presents the accessory as an annotation callout on the map.

## See Also

### Place information

- [`mapItemDetailSelectionAccessory(_:)`](mapcontent/mapitemdetailselectionaccessory(__)~6f126e.md) — Specifies the selection accessory to display for the selected map item content.
- [`mapFeatureSelectionAccessory(_:)`](../swiftui/view/mapfeatureselectionaccessory(__)~57f8bf.md) — Specifies the selection accessory to display for a `MapFeature`
- [`callout(_:)`](mapitemdetailselectionaccessorystyle/callout(__)~d4d0e5.md) — Presents the accessory as an annotation callout on the map.
- [`mapItemDetailPopover(isPresented:item:displaysMap:attachmentAnchor:)`](../swiftui/view/mapitemdetailpopover(ispresented_item_displaysmap_attachmentanchor_)~8a0e88.md) — Presents a map item detail popover.
- [`mapItemDetailPopover(isPresented:item:displaysMap:attachmentAnchor:arrowEdge:)`](../swiftui/view/mapitemdetailpopover(ispresented_item_displaysmap_attachmentanchor_arrowedge_)~104d16.md) — Presents a map item detail popover.
- [`mapItemDetailPopover(item:displaysMap:attachmentAnchor:)`](../swiftui/view/mapitemdetailpopover(item_displaysmap_attachmentanchor_)~b4d6df.md) — Presents a map item detail popover.
- [`mapItemDetailPopover(item:displaysMap:attachmentAnchor:arrowEdge:)`](../swiftui/view/mapitemdetailpopover(item_displaysmap_attachmentanchor_arrowedge_)~57cb3c.md) — Presents a map item detail popover.
- [`mapItemDetailSheet(isPresented:item:displaysMap:)`](../swiftui/view/mapitemdetailsheet(ispresented_item_displaysmap_)~e4dde0.md) — Presents a map item detail sheet.
- [`mapItemDetailSheet(item:displaysMap:)`](../swiftui/view/mapitemdetailsheet(item_displaysmap_)~e5b715.md) — Presents a map item detail sheet.
