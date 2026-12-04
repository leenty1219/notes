---
title: "creationSource"
path: /documentation/swiftui/filedocumentconfiguration/creationsource
url: https://developer.apple.com/documentation/swiftui/filedocumentconfiguration/creationsource
kind: property
module: SwiftUI
platforms: "iOS 27.0+ (deprecated 27.2), iPadOS 27.0+ (deprecated 27.2), Mac Catalyst 27.0+ (deprecated 27.2), visionOS 27.0+ (deprecated 27.2)"
---

# creationSource

*Instance Property*

The source associated with the button that created this document.

**Availability:** iOS 27.0+ (deprecated 27.2), iPadOS 27.0+ (deprecated 27.2), Mac Catalyst 27.0+ (deprecated 27.2), visionOS 27.0+ (deprecated 27.2)

```swift
var creationSource: DocumentCreationSource? { get }
```

## Discussion

On iOS, you can specify the source via a [`NewDocumentButton`](../newdocumentbutton.md) in [`DocumentGroupLaunchScene`](../documentgrouplaunchscene.md):

```swift
extension DocumentCreationSource {
    static let scanner: Self =
        DocumentCreationSource(id: "document-from-scanner")

    static let template: Self =
        DocumentCreationSource(id: "document-from-template")
}

DocumentGroupLaunchScene("Documents") {
    NewDocumentButton("Scan Document", source: .scanner)
    NewDocumentButton("New from Template", source: .template)
}
```

Use this property to determine which [`NewDocumentButton`](../newdocumentbutton.md) triggered the creation of the current document, allowing you to customize the UI accordingly.
