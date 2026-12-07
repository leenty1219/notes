---
title: "DocumentLaunchView"
path: /documentation/swiftui/documentlaunchview
url: https://developer.apple.com/documentation/swiftui/documentlaunchview
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+"
---

# DocumentLaunchView

*Structure*

A view to present when launching document-related user experience.

**Availability:** iOS 18.0+, iPadOS 18.0+

```swift
nonisolated struct DocumentLaunchView<Actions, DocumentView> where Actions : View, DocumentView : View
```

## Overview

> **Important**
>
> To create new documents, set [`UISupportsDocumentBrowser`](../bundleresources/information-property-list/uisupportsdocumentbrowser.md) to `YES` in your app’s information property list. Without this key, document creation doesn’t work.

Configure `DocumentLaunchView` to open and display files and trigger custom actions.

For example, an application that offers writing books can present the `DocumentLaunchView` as its launch view:

```swift
public import UniformTypeIdentifiers

struct BookEditorLaunchView: View {

    var body: some View {
        DocumentLaunchView(for: [.book]) {
            NewDocumentButton("Start New Book")
        } onDocumentOpen: { url in
            BookEditor(url)
        }
    }
}

struct BookEditor: View {
    init(_ url: URL) { }
}

extension UTType {
    static let book = UTType(exportedAs: "com.example.bookEditor")
}
```

> **Note**
>
>  An alternative to `DocumentLaunchView` is a scene variant of this API: [`DocumentGroupLaunchScene`](documentgrouplaunchscene.md). If the app definition contains `DocumentGroup` scenes, consider using a `DocumentGroupLaunchScene` instead of this view.

## Topics

### Creating a launch view with a background view

- [`init(_:for:_:onDocumentOpen:)`](documentlaunchview/init(__for___ondocumentopen_)~087c23.md) — Creates a view to present when launching document-related user experiences using a localized title and custom actions.
- [`init(_:for:_:onDocumentOpen:background:)`](documentlaunchview/init(__for___ondocumentopen_background_)~54dc08.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, and a background view.
- [`init(_:for:_:onDocumentOpen:background:backgroundAccessoryView:)`](documentlaunchview/init(__for___ondocumentopen_background_backgroundaccessoryview_)~b96c7a.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background view, and a background accessory view.
- [`init(_:for:_:onDocumentOpen:background:backgroundAccessoryView:overlayAccessoryView:)`](documentlaunchview/init(__for___ondocumentopen_background_backgroundaccessoryview_overlayaccessoryview_)~7d351a.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background view, and accessory views.
- [`init(_:for:_:onDocumentOpen:background:overlayAccessoryView:)`](documentlaunchview/init(__for___ondocumentopen_background_overlayaccessoryview_)~e0727d.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background view, and an overlay accessory view.
- [`init(_:for:_:onDocumentOpen:backgroundAccessoryView:)`](documentlaunchview/init(__for___ondocumentopen_backgroundaccessoryview_)~3597c8.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, and a background accessory view.
- [`init(_:for:_:onDocumentOpen:backgroundAccessoryView:overlayAccessoryView:)`](documentlaunchview/init(__for___ondocumentopen_backgroundaccessoryview_overlayaccessoryview_)~11f0b9.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, and accessory views.
- [`init(_:for:_:onDocumentOpen:overlayAccessoryView:)`](documentlaunchview/init(__for___ondocumentopen_overlayaccessoryview_)~7fa061.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, and an overlay accessory view.

### Creating a launch view with a background style

- [`init(_:for:backgroundStyle:_:onDocumentOpen:)`](documentlaunchview/init(__for_backgroundstyle___ondocumentopen_)~331860.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, and a background style.
- [`init(_:for:backgroundStyle:_:onDocumentOpen:backgroundAccessoryView:)`](documentlaunchview/init(__for_backgroundstyle___ondocumentopen_backgroundaccessoryview_)~61d933.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background style, and a background accessory view.
- [`init(_:for:backgroundStyle:_:onDocumentOpen:backgroundAccessoryView:overlayAccessoryView:)`](documentlaunchview/init(__for_backgroundstyle___ondocumentopen_backgroundaccessoryview_overlayaccessoryview_)~09953f.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background style, and accessory views.
- [`init(_:for:backgroundStyle:_:onDocumentOpen:overlayAccessoryView:)`](documentlaunchview/init(__for_backgroundstyle___ondocumentopen_overlayaccessoryview_)~f28576.md) — Creates a view to present when launching document-related user experiences using a localized title, custom actions, a background style, and an overlay accessory view.

### Displaying the launch view

- [`body`](documentlaunchview/body.md) — The body of the view.

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Configuring the document launch experience

- [`DocumentGroupLaunchScene`](documentgrouplaunchscene.md) — A launch scene for document-based applications.
- [`documentLaunchTitle(_:)`](scene/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](scene/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`documentLaunchTitle(_:)`](view/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](view/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`documentBrowserContextMenu(_:)`](view/documentbrowsercontextmenu(__)~8eaa6e.md) — Adds to a `DocumentLaunchView` actions that accept a list of selected files as their parameter.
- [`DocumentLaunchGeometryProxy`](documentlaunchgeometryproxy.md) — A proxy for access to the frame of the scene and its title view.
- [`DefaultDocumentGroupLaunchActions`](defaultdocumentgrouplaunchactions.md) — The default actions for the document group launch scene and the document launch view.
- [`NewDocumentButton`](newdocumentbutton.md) — A button that creates and opens new documents.
- [`DefaultNewDocumentButtonLabel`](defaultnewdocumentbuttonlabel.md) — The default label used for a new document button.
- [`DocumentCreationSource`](documentcreationsource.md) — Describes the source used to create a new document.
