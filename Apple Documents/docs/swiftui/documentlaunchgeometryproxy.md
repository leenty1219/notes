---
title: "DocumentLaunchGeometryProxy"
path: /documentation/swiftui/documentlaunchgeometryproxy
url: https://developer.apple.com/documentation/swiftui/documentlaunchgeometryproxy
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, visionOS 2.0+"
---

# DocumentLaunchGeometryProxy

*Structure*

A proxy for access to the frame of the scene and its title view.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, visionOS 2.0+

```swift
struct DocumentLaunchGeometryProxy
```

## Topics

### Getting the geometry

- [`frame`](documentlaunchgeometryproxy/frame.md) — Frame of the document launch interface.
- [`titleViewFrame`](documentlaunchgeometryproxy/titleviewframe.md) — Frame of the title view within the interface.

## See Also

### Configuring the document launch experience

- [`DocumentGroupLaunchScene`](documentgrouplaunchscene.md) — A launch scene for document-based applications.
- [`documentLaunchTitle(_:)`](scene/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](scene/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`DocumentLaunchView`](documentlaunchview.md) — A view to present when launching document-related user experience.
- [`documentLaunchTitle(_:)`](view/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](view/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`documentBrowserContextMenu(_:)`](view/documentbrowsercontextmenu(__)~8eaa6e.md) — Adds to a `DocumentLaunchView` actions that accept a list of selected files as their parameter.
- [`DefaultDocumentGroupLaunchActions`](defaultdocumentgrouplaunchactions.md) — The default actions for the document group launch scene and the document launch view.
- [`NewDocumentButton`](newdocumentbutton.md) — A button that creates and opens new documents.
- [`DefaultNewDocumentButtonLabel`](defaultnewdocumentbuttonlabel.md) — The default label used for a new document button.
- [`DocumentCreationSource`](documentcreationsource.md) — Describes the source used to create a new document.
