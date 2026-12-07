---
title: "CSImportExtension"
path: /documentation/corespotlight/csimportextension
url: https://developer.apple.com/documentation/corespotlight/csimportextension
kind: class
module: Core Spotlight
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# CSImportExtension

*Class*

An object that provides searchable attributes for file types that the app supports.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
class CSImportExtension
```

## Overview

To create a Spotlight File Import extension, add a target to your app using the Spotlight File Import extension template in Xcode. The template project contains a subclass of `CSImportExtension`. To index content on a user’s device, Core Spotlight loads your extension and invokes the [`update(_:forFileAt:)`](csimportextension/update(__forfileat_)~b7b70a.md) method. Core Spotlight passes a [`CSSearchableItemAttributeSet`](cssearchableitemattributeset.md) and URL of a file to the extension, and you set properties that are relevant for the file.

> **Important**
>
> Spotlight File Import extensions don’t provide functionality in macOS. To make custom files available to Spotlight in macOS, create a Spotlight importer plugin. For more information, refer to [Spotlight Importer Programming Guide](https://developer.apple.com/library/archive/documentation/Carbon/Conceptual/MDImporters/MDImporters.html#//apple_ref/doc/uid/TP40001267).

Typically, your extension loads details about the file and uses that information to set properties of the attribute set. For example, if your app contains files that are notes the user creates, it does the following:

```swift
class NoteImporter: CSImportExtension {
    override func update(_ attributes: CSSearchableItemAttributeSet, forFileAt contentURL: URL) throws {
        // NoteDetails is an app-defined object that encapsulates a note.
        guard let note = NoteDetails.noteDetails(for: contentURL) else {
            throw NoteError.noteNotFound
        }
        attributes.title = note.title
        attributes.contentCreationDate = note.creationDate
        attributes.userCreated = NSNumber(booleanLiteral: true)
    }
}
```

> **Important**
>
>  Core Spotlight indexes files in batches and may call [`update(_:forFileAt:)`](csimportextension/update(__forfileat_)~b7b70a.md) simultaneously on multiple queues with different values of `contentURL`.

To specify the file types your app supports, set the value of [`CSSupportedContentTypes`](../bundleresources/information-property-list/nsextension/nsextensionattributes/cssupportedcontenttypes.md) in your extension’s `Info.plist` file to an array of file type identifiers. For more information about file type identifiers, see [`Uniform Type Identifiers`](../uniformtypeidentifiers.md). The app in the previous example configures the extension’s `Info.plist` as follows:

```swift
<key>NSExtension</key>
<dict>
    <key>NSExtensionPointIdentifier</key>
    <string>com.apple.spotlight.import</string>
    <key>NSExtensionPrincipalClass</key>
    <string>FileImporter</string>
    <key>NSExtensionAttributes</key>
    <dict>
        <key>CSSupportedContentTypes</key>
        <array>
            <string>com.example.mynoteapp.note</string>
        </array>
    </dict>
</dict>

```

## Topics

### Providing searchable attributes

- [`update(_:forFileAt:)`](csimportextension/update(__forfileat_)~b7b70a.md) — Provides searchable attributes for a file at the specified URL.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Spotlight app extensions

- [Regenerating your app’s indexes on demand](regenerating-your-app-s-indexes-on-demand.md) — Create an app extension to maintain your app’s indexes and regenerate them as needed.
- [`CSIndexExtensionRequestHandler`](csindexextensionrequesthandler.md) — An interface that implements an index-maintenance app extension.
