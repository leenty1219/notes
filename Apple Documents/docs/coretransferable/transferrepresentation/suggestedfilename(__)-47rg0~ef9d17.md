---
title: "suggestedFileName(_:)"
path: /documentation/coretransferable/transferrepresentation/suggestedfilename(_:)-47rg0
url: https://developer.apple.com/documentation/coretransferable/transferrepresentation/suggestedfilename(_:)-47rg0
kind: method
module: Core Transferable
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# suggestedFileName(_:)

*Instance Method*

Provides a filename to use if the receiver chooses to write the item to disk.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func suggestedFileName(_ fileName: @escaping @Sendable (Self.Item) -> String?) -> some TransferRepresentation<Self.Item>

```

## Parameters

- `fileName`: The optional closure that returns the suggested filename including the filename extension. If several suggested file names are specified on an item, only the last one will be used.

## Discussion

Any transfer representation can be written to disk.

```swift
struct Note: Transferable {
    var title: String
    var body: String
    static var transferRepresentation: some TransferRepresentation {
        ProxyRepresentation(exporting: \.body)
            .suggestedFileName { $0.title + ".txt" }
     }
 }
```
