---
title: "LPLinkMetadata"
path: /documentation/linkpresentation/lplinkmetadata
url: https://developer.apple.com/documentation/linkpresentation/lplinkmetadata
kind: class
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# LPLinkMetadata

*Class*

An object that contains metadata about a URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class LPLinkMetadata
```

## Overview

Use [`LPLinkMetadata`](lplinkmetadata.md) to store the metadata about a URL, including its title, icon, images and video.

Fetch metadata using [`LPMetadataProvider`](lpmetadataprovider.md). For remote URLs, cache the metadata locally to avoid the data and performance cost of fetching it from the internet every time you present it. [`LPLinkMetadata`](lplinkmetadata.md) is serializable with [`NSSecureCoding`](../foundation/nssecurecoding.md).

For local file URLs, the [`Quick Look Thumbnailing`](../quicklookthumbnailing.md) API retrieves a representative thumbnail for the file, if possible.

## Provide custom metadata

Say your app already has a database of links, with titles and images that weren’t fetched by [`LPMetadataProvider`](lpmetadataprovider.md). You don’t have to fetch new metadata from the internet in order to accelerate the share sheet or to present a rich link. Instead, you can fill in the fields of [`LPLinkMetadata`](lplinkmetadata.md) yourself.

Create an [`LPLinkMetadata`](lplinkmetadata.md) object, and fill in at least the [`originalURL`](lplinkmetadata/originalurl.md) and [`url`](lplinkmetadata/url.md) fields, plus whatever additional information you have.

```swift
func activityViewControllerLinkMetadata(_: UIActivityViewController) -> LPLinkMetadata? {
    let metadata = LPLinkMetadata()
    metadata.originalURL = URL(string: "https://www.example.com/apple-pie")
    metadata.url = metadata.originalURL
    metadata.title = "The Greatest Apple Pie In The World"
    metadata.imageProvider = NSItemProvider.init(contentsOf:
        Bundle.main.url(forResource: "apple-pie", withExtension: "jpg"))
    return metadata
}
```

## Accelerate the share sheet preview

For existing apps that share URLs, the share sheet automatically presents a preview of the link. The preview first shows a placeholder link icon alongside the base URL while fetching the link’s metadata over the network. The preview updates once the link’s icon and title become available.

If you already have an [`LPLinkMetadata`](lplinkmetadata.md) object for a URL, pass it to the share sheet to present the preview instantly, without fetching data over the network. In your implementation of [`activityViewControllerLinkMetadata(_:)`](../uikit/uiactivityitemsource/activityviewcontrollerlinkmetadata(__)~c6489e.md), return the metadata object.

```swift
func activityViewControllerLinkMetadata(_:
UIActivityViewController) -> LPLinkMetadata? {
    return self.metadata
}
```

If the user chooses to share to Messages, the same metadata passes directly through, providing a smooth and seamless experience with no unnecessary loading.

## Topics

### Identifying the link

- [`url`](lplinkmetadata/url.md) — The URL that returned the metadata, taking server-side redirects into account.
- [`originalURL`](lplinkmetadata/originalurl.md) — The original URL of the metadata request.

### Getting the link’s title

- [`title`](lplinkmetadata/title.md) — A representative title for the URL.

### Getting the link’s images

- [`iconProvider`](lplinkmetadata/iconprovider.md) — An object that retrieves data corresponding to a representative icon for the URL.
- [`imageProvider`](lplinkmetadata/imageprovider.md) — An object that retrieves data corresponding to a representative image for the URL.

### Getting the link’s video

- [`remoteVideoURL`](lplinkmetadata/remotevideourl.md) — A remote URL corresponding to a representative video for the URL.
- [`videoProvider`](lplinkmetadata/videoprovider.md) — An object that retrieves data corresponding to a representative video for the URL.

### Initializers

- [`init(coder:)`](lplinkmetadata/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Link metadata

- [`LPMetadataProvider`](lpmetadataprovider.md) — An object that retrieves metadata for a URL.
