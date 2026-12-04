---
title: "CodableRepresentation"
path: /documentation/coretransferable/codablerepresentation
url: https://developer.apple.com/documentation/coretransferable/codablerepresentation
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# CodableRepresentation

*Structure*

A transfer representation for types that participate in Swift’s protocols for encoding and decoding.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@preconcurrency struct CodableRepresentation<Item, Encoder, Decoder> where Item : Transferable, Item : Decodable, Item : Encodable, Encoder : TopLevelEncoder, Encoder : Sendable, Decoder : TopLevelDecoder, Decoder : Sendable, Encoder.Output == Data, Decoder.Input == Data
```

## Mentioned in

- [Choosing a transfer representation for a model type](choosing-a-transfer-representation-for-a-model-type.md)

## Overview

```swift
struct Todo: Codable, Transferable {
    var text: String
    var isDone = false

    static var transferRepresentation: some TransferRepresentation {
        CodableRepresentation(contentType: .todo)
    }
}

 extension UTType {
     static let todo = UTType(exportedAs: "com.example.todo")
}
```

> **Important**
>
> If your app declares custom uniform type identifiers, include corresponding entries in the app’s `Info.plist`. For more information, see [Defining file and data types for your app](../uniformtypeidentifiers/defining-file-and-data-types-for-your-app.md).

## Topics

### Creating a transfer representation

- [`init(for:contentType:)`](codablerepresentation/init(for_contenttype_)~fb292a.md) — Creates a transfer representation for a given type and type identifier.
- [`init(for:contentType:encoder:decoder:)`](codablerepresentation/init(for_contenttype_encoder_decoder_)~7fba66.md) — Creates a transfer representation for a given type with the encoder and decoder you supply.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TransferRepresentation`](transferrepresentation.md) — A declarative description of the process of importing and exporting a transferable item.

## See Also

### Data transfer

- [`DataRepresentation`](datarepresentation.md) — A transfer representation for types that provide their own binary data conversion.
