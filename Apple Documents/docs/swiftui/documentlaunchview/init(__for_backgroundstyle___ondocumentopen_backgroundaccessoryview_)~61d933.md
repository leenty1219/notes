---
title: "init(_:for:backgroundStyle:_:onDocumentOpen:backgroundAccessoryView:)"
path: /documentation/swiftui/documentlaunchview/init(_:for:backgroundstyle:_:ondocumentopen:backgroundaccessoryview:)
url: https://developer.apple.com/documentation/swiftui/documentlaunchview/init(_:for:backgroundstyle:_:ondocumentopen:backgroundaccessoryview:)
kind: init
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+"
---

# init(_:for:backgroundStyle:_:onDocumentOpen:backgroundAccessoryView:)

*Initializer*

Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background style, and a background accessory view.

**Availability:** iOS 18.0+, iPadOS 18.0+

```swift
@export(implementation) nonisolated init<B>(_ title: LocalizedStringResource, for contentTypes: [UTType], backgroundStyle: B, @ContentBuilder _ actions: () -> Actions, @ContentBuilder onDocumentOpen: @escaping (URL) -> DocumentView, @ContentBuilder backgroundAccessoryView: @escaping (DocumentLaunchGeometryProxy) -> some View) where B : ShapeStyle
```

## Parameters

- `title`: A title resource to use for the view title.
- `contentTypes`: Content types that the view can open.
- `backgroundStyle`: An optional background style of the view.
- `actions`: A content builder returning the view’s actions
- `onDocumentOpen`: A closure that handles an open file.
- `backgroundAccessoryView`: A content builder for returning the view’s background accessory view.

## Discussion

> **Note**
>
>  An alternative to `DocumentLaunchView` is a scene variant of this API: [`DocumentGroupLaunchScene`](../documentgrouplaunchscene.md). If the app definition contains `DocumentGroup` scenes, consider using a `DocumentGroupLaunchScene` instead of this view.

## See Also

### Creating a launch view with a background style

- [`init(_:for:backgroundStyle:_:onDocumentOpen:)`](init(__for_backgroundstyle___ondocumentopen_)~331860.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, and a background style.
- [`init(_:for:backgroundStyle:_:onDocumentOpen:backgroundAccessoryView:overlayAccessoryView:)`](init(__for_backgroundstyle___ondocumentopen_backgroundaccessoryview_overlayaccessoryview_)~09953f.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background style, and accessory views.
- [`init(_:for:backgroundStyle:_:onDocumentOpen:overlayAccessoryView:)`](init(__for_backgroundstyle___ondocumentopen_overlayaccessoryview_)~f28576.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background style, and an overlay accessory view.
