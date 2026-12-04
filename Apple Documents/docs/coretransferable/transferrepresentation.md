---
title: "TransferRepresentation"
path: /documentation/coretransferable/transferrepresentation
url: https://developer.apple.com/documentation/coretransferable/transferrepresentation
kind: protocol
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# TransferRepresentation

*Protocol*

A declarative description of the process of importing and exporting a transferable item.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol TransferRepresentation<Item> : Sendable
```

## Overview

Combine multiple existing transfer representations to compose a single transfer representation that describes how to transfer an item in multiple scenarios.

The following shows a `Greeting` type that transfers both as a `Codable` type and by proxy through its `message` string.

```swift
import UniformTypeIdentifiers

struct Greeting: Codable, Transferable {
    let message: String
    var displayInAllCaps: Bool = false

    static var transferRepresentation: some TransferRepresentation {
        CodableRepresentation(contentType: .greeting)
        ProxyRepresentation(exporting: \.message)
    }
}

extension UTType {
    static let greeting = UTType(exportedAs: "com.example.greeting")
}
```

## Topics

### Implementing a transfer representation

- [`body`](transferrepresentation/body-swift.property.md) — A builder expression that describes the process of importing and exporting an item.
- [`Body`](transferrepresentation/body-swift.associatedtype.md) — The transfer representation for the item.
- [`Item`](transferrepresentation/item.md) — The type of the item that’s being transferred.

### Configuring exports

- [`exportingCondition(_:)`](transferrepresentation/exportingcondition(__)~b8e7cc.md) — Prevents the system from exporting an item if it does not meet the supplied condition.

### Controlling visibility

- [`visibility(_:)`](transferrepresentation/visibility(__)~7e810d.md) — Specifies the kinds of apps and processes that can see an item in transit.

### Instance Methods

- [`suggestedFileName(_:)`](transferrepresentation/suggestedfilename(__)-2yln2~5961f9.md) — Provides a filename to use if the receiver chooses to write the item to disk.
- [`suggestedFileName(_:)`](transferrepresentation/suggestedfilename(__)-47rg0~ef9d17.md) — Provides a filename to use if the receiver chooses to write the item to disk.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`CodableRepresentation`](codablerepresentation.md) — A transfer representation for types that participate in Swift’s protocols for encoding and decoding.
- [`DataRepresentation`](datarepresentation.md) — A transfer representation for types that provide their own binary data conversion.
- [`FileRepresentation`](filerepresentation.md) — A transfer representation for types that transfer as a file URL.
- [`ProxyRepresentation`](proxyrepresentation.md) — A transfer representation that uses another type’s transfer representation as its own.
- [`TupleTransferRepresentation`](tupletransferrepresentation.md) — A wrapper type for tuples that contain transfer representations.

## See Also

### Essentials

- [`Transferable`](transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.
- [Choosing a transfer representation for a model type](choosing-a-transfer-representation-for-a-model-type.md) — Define a custom representation for your data using a combination of built-in types.
