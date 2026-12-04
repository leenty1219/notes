---
title: "DocumentGroupLaunchScene"
path: /documentation/swiftui/documentgrouplaunchscene
url: https://developer.apple.com/documentation/swiftui/documentgrouplaunchscene
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, visionOS 2.0+"
---

# DocumentGroupLaunchScene

*Structure*

A launch scene for document-based applications.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, visionOS 2.0+

```swift
nonisolated struct DocumentGroupLaunchScene<Actions> where Actions : View
```

## Overview

You can use this launch scene alongside [`DocumentGroup`](documentgroup.md) scenes. If you don’t implement a `DocumentGroup` in the app declaration, you can get the same design by implementing a [`DocumentLaunchView`](documentlaunchview.md).

If you don’t provide the title of the scene, it displays the application name. If you don’t provide the actions builder, the scene has the default “Create Document” action that creates new documents. To customize the document launch experience, you can replace the standard screen background and title, add decorative views, and add custom actions.

A `DocumentGroupLaunchScene` configures the document browser on the bottom sheet to open content types from all the document groups in the app definition. A `DocumentGroupLaunchScene` also configures the document groups to create documents of the first content type that your application can create and write.

If you provide one or two actions, each one appears as its own button. If you provide more than two actions, only the first action appears as a button; SwiftUI groups the remaining actions into a secondary “More” menu. Because people can’t create a new document from within that menu, place [`NewDocumentButton`](newdocumentbutton.md) as the first action, or as the second action only when you provide exactly two actions in total. Use [`Button`](button.md) for any actions beyond the first two.

For more information, see `FileDocument.writableContentTypes` and `ReferenceFileDocument.writableContentTypes`.

## Topics

### Creating a launch scene with a background view

- [`init(_:_:background:)`](documentgrouplaunchscene/init(____background_)~ba7e4e.md) — Creates a launch scene for document-based applications with a title, a set of actions, and a background.
- [`init(_:_:background:backgroundAccessoryView:)`](documentgrouplaunchscene/init(____background_backgroundaccessoryview_)~8cdadb.md) — Creates a launch scene for document-based applications with a title, a set of actions, a background, and a background accessory view.
- [`init(_:_:background:backgroundAccessoryView:overlayAccessoryView:)`](documentgrouplaunchscene/init(____background_backgroundaccessoryview_overlayaccessoryview_)~b91280.md) — Creates a launch scene for document-based applications with a title, a set of actions, and a background.
- [`init(_:_:background:overlayAccessoryView:)`](documentgrouplaunchscene/init(____background_overlayaccessoryview_)~4fa6bb.md) — Creates a launch scene for document-based applications with a title, a set of actions, a background, and an overlay accessory view.

### Creating a launch scene with a background style

- [`init(_:backgroundStyle:_:)`](documentgrouplaunchscene/init(__backgroundstyle___)~c9362f.md) — Creates a launch scene for document-based applications with a title, a background style, and a set of actions.
- [`init(_:backgroundStyle:_:backgroundAccessoryView:)`](documentgrouplaunchscene/init(__backgroundstyle___backgroundaccessoryview_)~9fba23.md) — Creates a launch scene for document-based applications with a title, a background style, a set of actions, and a background accessory view.
- [`init(_:backgroundStyle:_:backgroundAccessoryView:overlayAccessoryView:)`](documentgrouplaunchscene/init(__backgroundstyle___backgroundaccessoryview_overlayaccessoryview_)~4b8a41.md) — Creates a launch scene for document-based applications with a title, a background style, a set of actions, and background and overlay accessory views.
- [`init(_:backgroundStyle:_:overlayAccessoryView:)`](documentgrouplaunchscene/init(__backgroundstyle___overlayaccessoryview_)~a35421.md) — Creates a launch scene for document-based applications with a title, a background style, a set of actions, and an overlay accessory view.

## Relationships

### Conforms To

- [`Scene`](scene.md) — A part of an app’s user interface with a life cycle managed by the system.

## See Also

### Configuring the document launch experience

- [`documentLaunchTitle(_:)`](scene/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](scene/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`DocumentLaunchView`](documentlaunchview.md) — A view to present when launching document-related user experience.
- [`documentLaunchTitle(_:)`](view/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](view/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`documentBrowserContextMenu(_:)`](view/documentbrowsercontextmenu(__)~8eaa6e.md) — Adds to a `DocumentLaunchView` actions that accept a list of selected files as their parameter.
- [`DocumentLaunchGeometryProxy`](documentlaunchgeometryproxy.md) — A proxy for access to the frame of the scene and its title view.
- [`DefaultDocumentGroupLaunchActions`](defaultdocumentgrouplaunchactions.md) — The default actions for the document group launch scene and the document launch view.
- [`NewDocumentButton`](newdocumentbutton.md) — A button that creates and opens new documents.
- [`DefaultNewDocumentButtonLabel`](defaultnewdocumentbuttonlabel.md) — The default label used for a new document button.
- [`DocumentCreationSource`](documentcreationsource.md) — Describes the source used to create a new document.
