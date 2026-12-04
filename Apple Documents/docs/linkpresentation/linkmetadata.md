---
title: "LinkMetadata"
path: /documentation/linkpresentation/linkmetadata
url: https://developer.apple.com/documentation/linkpresentation/linkmetadata
kind: struct
module: Link Presentation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# LinkMetadata

*Structure*

A structure containing metadata about a URL.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
nonisolated struct LinkMetadata
```

## Overview

Use [`LinkMetadata`](linkmetadata.md) to store metadata about a URL, including its title, icon, images, and video.

Fetch metadata using [`LPMetadataProvider`](lpmetadataprovider.md). For remote URLs, cache the metadata locally to avoid the data and performance cost of fetching it from the internet every time you present it. [`LinkMetadata`](linkmetadata.md) is also serializable and conforms to `Codable`.

## Topics

### Structures

- [`LinkMetadata.Attachment`](linkmetadata/attachment.md) — Describes a kind of attachment to the metadata.

### Initializers

- [`init(_:)`](linkmetadata/init(__)~00a2b9.md) — Creates a [`LinkMetadata`](linkmetadata.md) value from a [`LPLinkMetadata`](lplinkmetadata.md) instance.
- [`init(fetching:timeout:includeSubresources:)`](linkmetadata/init(fetching_timeout_includesubresources_)-69bj2~f5a0f0.md) — Creates a [`LinkMetadata`](linkmetadata.md) value from the specified properties by fetching the specified URL.
- [`init(fetching:timeout:includeSubresources:)`](linkmetadata/init(fetching_timeout_includesubresources_)-7rkd9~2f0af3.md) — Creates a [`LinkMetadata`](linkmetadata.md) value from the specified properties by fetching the URL using the specified request.
- [`init(url:)`](linkmetadata/init(url_)~0e5440.md) — Creates a new [`LinkMetadata`](linkmetadata.md) value for the specified URL.

### Instance Properties

- [`originalURL`](linkmetadata/originalurl.md) — The original URL of the metadata request.
- [`remoteVideo`](linkmetadata/remotevideo.md) — A remote URL corresponding to a representative video for the URL
- [`title`](linkmetadata/title.md) — A representative title for the URL.
- [`url`](linkmetadata/url.md) — The URL that returned the metadata, taking server-side redirects into account.

### Instance Methods

- [`containsMedia(_:exportableAs:)`](linkmetadata/containsmedia(__exportableas_)~618a5b.md) — Determines if a specific `Transferable` type can be loaded for an attachment in the metadata.
- [`media(_:as:)`](linkmetadata/media(__as_)~35b6c4.md) — Loads the media data of this metadata for an attachment as the specified Transferable type if possible.
- [`setMedia(_:for:)`](linkmetadata/setmedia(__for_)~dc790e.md) — Sets the media data in the metadata for an attachment.

### Type Aliases

- [`LinkMetadata.Specification`](linkmetadata/specification.md)
- [`LinkMetadata.UnwrappedType`](linkmetadata/unwrappedtype.md)
- [`LinkMetadata.ValueType`](linkmetadata/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](linkmetadata/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DisplayRepresentable`](../appintents/displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InstanceDisplayRepresentable`](../appintents/instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`PersistentlyIdentifiable`](../appintents/persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Transferable`](../coretransferable/transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.
- [`TypeDisplayRepresentable`](../appintents/typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
