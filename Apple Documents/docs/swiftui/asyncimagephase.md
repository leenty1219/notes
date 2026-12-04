---
title: "AsyncImagePhase"
path: /documentation/swiftui/asyncimagephase
url: https://developer.apple.com/documentation/swiftui/asyncimagephase
kind: enum
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AsyncImagePhase

*Enumeration*

The current phase of the asynchronous image loading operation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum AsyncImagePhase
```

## Overview

When you create an [`AsyncImage`](asyncimage.md) instance with the [`init(url:scale:transaction:content:)`](asyncimage/init(url_scale_transaction_content_)~f356cf.md) initializer, you define the appearance of the view using a `content` closure. SwiftUI calls the closure with a phase value at different points during the load operation to indicate the current state. Use the phase to decide what to draw. For example, you can draw the loaded image if it exists, a view that indicates an error, or a placeholder:

```swift
AsyncImage(url: URL(string: "https://example.com/icon.png")) { phase in
    if let image = phase.image {
        image // Displays the loaded image.
    } else if phase.error != nil {
        Color.red // Indicates an error.
    } else {
        Color.blue // Acts as a placeholder.
    }
}
```

## Topics

### Getting load phases

- [`AsyncImagePhase.empty`](asyncimagephase/empty.md) — No image is loaded.
- [`AsyncImagePhase.success(_:)`](asyncimagephase/success(__)~a4517d.md) — An image successfully loaded.
- [`AsyncImagePhase.failure(_:)`](asyncimagephase/failure(__)~c3e453.md) — An image failed to load with an error.

### Getting the image

- [`image`](asyncimagephase/image.md) — The loaded image, if any.

### Getting the error

- [`error`](asyncimagephase/error.md) — The error that occurred when attempting to load an image, if any.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Loading images asynchronously

- [`AsyncImage`](asyncimage.md) — A view that asynchronously loads and displays an image.
