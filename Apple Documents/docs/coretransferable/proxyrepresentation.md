---
title: "ProxyRepresentation"
path: /documentation/coretransferable/proxyrepresentation
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ProxyRepresentation

*Structure*

A transfer representation that uses another type’s transfer representation as its own.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct ProxyRepresentation<Item, ProxyRepresentation> where Item : Transferable, ProxyRepresentation : Transferable
```

## Mentioned in

- [Choosing a transfer representation for a model type](choosing-a-transfer-representation-for-a-model-type.md)

## Overview

Use this representation to rely on an existing transfer representation that’s suitable for the type. For example,  a `Note` type might use the [`String`](../swift/string.md) structure’s built-in [`Transferable`](transferable.md) conformance — a plain text representation — so it can be pasted into any text editor:

```swift
struct Note: Transferable {
    var body: String

    static var transferRepresentation: some TransferRepresentation {
        ProxyRepresentation(\.body)
    }
}
```

`ProxyRepresentation` makes it easy to provide alternative representations for receivers that don’t support the preferred custom format.

```swift
 struct Todo: Transferable, Codable {
    var text: String
    var isDone = false

    static var transferRepresentation: some TransferRepresentation {
        CodableRepresentation(contentType: .todo)
        ProxyRepresentation(\.text)
    }
}

 extension UTType {
     static let todo = UTType(exportedAs: "com.example.todo")
 }
```

Write the order of the representations in the `transferRepresentation` property from more preferred to less preferred. In the previous example, if the receiver knows about the custom `com.example.todo` content type, it will receive that custom content type. Using a `ProxyRepresentation` as the alternative lets people paste the to-do item in any text editor that doesn’t support the `com.example.todo` content type but works with text formats.

`ProxyRepresentation` is a convenience, and its evaluation isn’t supposed to be calculation-heavy. Don’t perform long-running work in `exporting` and `importing` closures. They shouldn’t contain network requests, file operations, or other potentially time-consuming tasks as they can cause delays during operations with `Transferable` items.

Use [`FileRepresentation`](filerepresentation.md) or [`DataRepresentation`](datarepresentation.md) to read and write files or for other lengthy tasks.

## Topics

### Initializers

- [`init(exporting:)`](proxyrepresentation/init(exporting_)-6gjdh~47a2a6.md) — Creates a transfer representation that’s exported by proxy through another transfer representation. *(deprecated)*
- [`init(exporting:)`](proxyrepresentation/init(exporting_)-q3qp~7f4edd.md) — Creates a transfer representation that’s exported by proxy through another transfer representation.
- [`init(exporting:importing:)`](proxyrepresentation/init(exporting_importing_)-4aiur~e3277f.md) — Creates a transfer representation that’s imported and exported by proxy through another transfer representation.
- [`init(exporting:importing:)`](proxyrepresentation/init(exporting_importing_)-8q8zv~451f0b.md) — Creates a transfer representation that’s imported and exported by proxy through another transfer representation. *(deprecated)*
- [`init(exporting:importing:)`](proxyrepresentation/init(exporting_importing_)-h69f~e17402.md) — Creates a transfer representation that’s imported and exported by proxy through another transfer representation.
- [`init(importing:)`](proxyrepresentation/init(importing_)-4w9l5~8f6d2d.md) — Creates a transfer representation that’s imported by proxy through another transfer representation.
- [`init(importing:)`](proxyrepresentation/init(importing_)-pq40~d212e3.md) — Creates a transfer representation that’s imported by proxy through another transfer representation.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TransferRepresentation`](transferrepresentation.md) — A declarative description of the process of importing and exporting a transferable item.

## See Also

### Transfer customization

- [`TransferRepresentationVisibility`](transferrepresentationvisibility.md) — The visibility levels that specify the kinds of apps and processes that can see an item in transit.
