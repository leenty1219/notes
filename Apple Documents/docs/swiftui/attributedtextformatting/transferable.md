---
title: "AttributedTextFormatting.Transferable"
path: /documentation/swiftui/attributedtextformatting/transferable
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/transferable
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedTextFormatting.Transferable

*Structure*

A transferable representation of an attributed string interpreted in a SwiftUI environment.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Transferable
```

## Overview

Use this type e.g. with drag and drop APIs or to create a [`fileExporter(isPresented:item:contentTypes:defaultFilename:onCompletion:onCancellation:)`](../view/fileexporter(ispresented_item_contenttypes_defaultfilename_oncompletion_oncancellation_)~c596c9.md).

```swift
struct RichTextEditorView: View {
    @State private var text: AttributedString = ""
    @Environment(\.self) private var environment
    @State private var fileExporterIsPresented: Bool = false

    var body: some View {
        TextEditor(text: $text)
            .toolbar {
                Button("Save") {
                    fileExporterIsPresented = true
                }
            }
            .fileExporter(
                isPresented: $fileExporterIsPresented,
                item: AttributedTextFormatting.Transferable(text: text, in: environment)
            ) { result in
                handleResult(result)
            }
            .dropDestination(
                for: AttributedTextFormatting.Transferable.self
            ) { transferables, _ in
                text.replaceSelection(
                    &selection,
                    with: transferables.map {
                        AttributedString(transferable: $0, in: environment)
                    }.joined(separator: AttributedString("\n")))
                return true
            }
    }
}
```

To extract text the text after importing, use attributed string’s `Foundation/AttributedString/init(transferable:in:)`.

Supported content types include:

- [`rtfd`](../../uniformtypeidentifiers/uttype-swift.struct/rtfd.md)
- [`rtf`](../../uniformtypeidentifiers/uttype-swift.struct/rtf.md)

## Topics

### Initializers

- [`init(text:in:)`](transferable/init(text_in_)~321711.md) — Create a transferable representation of an attributed string as interpreted in a SwiftUI environment.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Transferable`](../../coretransferable/transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.
