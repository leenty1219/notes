---
title: "init(_:_:background:backgroundAccessoryView:overlayAccessoryView:)"
path: /documentation/swiftui/documentgrouplaunchscene/init(_:_:background:backgroundaccessoryview:overlayaccessoryview:)
url: https://developer.apple.com/documentation/swiftui/documentgrouplaunchscene/init(_:_:background:backgroundaccessoryview:overlayaccessoryview:)
kind: init
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, visionOS 2.0+"
---

# init(_:_:background:backgroundAccessoryView:overlayAccessoryView:)

*Initializer*

Creates a launch scene for document-based applications with a title, a set of actions, and a background.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, visionOS 2.0+

```swift
@export(implementation) nonisolated init(_ title: LocalizedStringResource, @ContentBuilder _ actions: () -> Actions, @ContentBuilder background: () -> some View, @ContentBuilder backgroundAccessoryView: @escaping (DocumentLaunchGeometryProxy) -> some View, @ContentBuilder overlayAccessoryView: @escaping (DocumentLaunchGeometryProxy) -> some View)
```

## Parameters

- `title`: A resource to use for the view title.
- `actions`: A content builder for returning the view’s actions.
- `background`: The background of the scene.
- `backgroundAccessoryView`: A content builder for returning the view’s background accessory view.
- `overlayAccessoryView`: A content builder for returning the view’s overlay accessory view.

## Discussion

Use a `DocumentGroupLaunchScene` alongside any [`DocumentGroup`](../documentgroup.md) scenes. If you don’t implement a `DocumentGroup` in the app declaration, you can get the same design by implementing a [`DocumentLaunchView`](../documentlaunchview.md).

## See Also

### Creating a launch scene with a background view

- [`init(_:_:background:)`](init(____background_)~ba7e4e.md) — Creates a launch scene for document-based applications with a title, a set of actions, and a background.
- [`init(_:_:background:backgroundAccessoryView:)`](init(____background_backgroundaccessoryview_)~8cdadb.md) — Creates a launch scene for document-based applications with a title, a set of actions, a background, and a background accessory view.
- [`init(_:_:background:overlayAccessoryView:)`](init(____background_overlayaccessoryview_)~4fa6bb.md) — Creates a launch scene for document-based applications with a title, a set of actions, a background, and an overlay accessory view.
