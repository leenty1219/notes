---
title: "openDocument"
path: /documentation/swiftui/environmentvalues/opendocument
url: https://developer.apple.com/documentation/swiftui/environmentvalues/opendocument
kind: property
module: SwiftUI
platforms: "macOS 13.0+"
---

# openDocument

*Instance Property*

An action in the environment that presents an existing document.

**Availability:** macOS 13.0+

```swift
var openDocument: OpenDocumentAction { get }
```

## Discussion

Use the `openDocument` environment value to get the instance of the [`OpenDocumentAction`](../opendocumentaction.md) structure for a given [`Environment`](../environment.md). Then call the instance to present an existing document. You call the instance directly because it defines a [`callAsFunction(at:)`](../opendocumentaction/callasfunction(at_)~df268e.md) method that Swift calls when you call the instance.

For example, you can create a button that opens the document at the specified URL:

```swift
struct OpenDocumentButton: View {
    var url: URL
    @Environment(\.openDocument) private var openDocument

    var body: some View {
        Button(url.deletingPathExtension().lastPathComponent) {
            Task {
                do {
                    try await openDocument(at: url)
                } catch {
                    // Handle error
                }
            }
        }
    }
}
```

The above example uses a `do-catch` statement to handle any errors that the open document action might throw. It also places the action inside a task and awaits the result because the action operates asynchronously.

To present an existing document, your app must define a [`DocumentGroup`](../documentgroup.md) that handles the content type of the specified file. For a document that’s already open, the system brings the existing window to the front. Otherwise, the system opens a new window.

## See Also

### Opening a document programmatically

- [`newDocument`](newdocument.md) — An action in the environment that presents a new document.
- [`NewDocumentAction`](../newdocumentaction.md) — An action that presents a new document.
- [`OpenDocumentAction`](../opendocumentaction.md) — An action that presents an existing document.
