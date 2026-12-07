---
title: "AsyncImage"
path: /documentation/swiftui/asyncimage
url: https://developer.apple.com/documentation/swiftui/asyncimage
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AsyncImage

*Structure*

A view that asynchronously loads and displays an image.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
nonisolated struct AsyncImage<Content> where Content : View
```

## Overview

This view uses the shared [`URLSession`](../foundation/urlsession.md) instance to load an image from a URL that you specify, and then display it. For example, you can display an icon that’s stored on a server:

```swift
AsyncImage(url: URL(string: "https://example.com/icon.png"))
    .frame(width: 200, height: 200)
```

Until the image loads, the view displays a standard placeholder that fills the available space. After the load completes successfully, the view updates to display the image. In the example above, the icon is smaller than the frame, and so appears smaller than the placeholder.

![A diagram that shows a grey box on the left, the SwiftUI icon on the](https://developer.apple.com/images/com.apple.SwiftUI/AsyncImage-1@2x.png)

> **Important**
>
> You can’t apply image-specific modifiers, like [`resizable(capInsets:resizingMode:)`](image/resizable(capinsets_resizingmode_)~6b9b63.md), directly to an `AsyncImage`. Instead, apply them to the [`Image`](image.md) instance that your `content` closure gets when defining the view’s appearance.

You can manipulate the loaded image in the `content` parameter using [`init(url:scale:content:placeholder:)`](asyncimage/init(url_scale_content_placeholder_)~d12a62.md). For example, you can add a modifier to make the loaded image resizable:

```swift
AsyncImage(url: URL(string: "https://example.com/icon.png")) { image in
    image.resizable()
} placeholder: {
    ProgressView()
}
.frame(width: 50, height: 50)
```

With this initializer, you can also specify a custom placeholder. In the code in the previous example, SwiftUI shows a [`ProgressView`](progressview.md) first, and then the image scaled to fit in the specified frame:

![A diagram that shows a progress view on the left, the SwiftUI icon on the](https://developer.apple.com/images/com.apple.SwiftUI/AsyncImage-2@2x.png)

If you use an [`Image`](image.md) as a placeholder view and it doesn’t load, SwiftUI doesn’t show anything as a placeholder and doesn’t report an error.

To gain more control over the loading process, use the [`init(url:scale:transaction:content:)`](asyncimage/init(url_scale_transaction_content_)~f356cf.md) initializer, which takes a `content` closure that receives an [`AsyncImagePhase`](asyncimagephase.md) to indicate the state of the loading operation. Return a view that’s appropriate for the current phase:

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

In iOS 27, macOS 27, watchOS 27, tvOS 27, and visionOS 27 and later, `AsyncImage` caches downloaded image data following the transport protocol. The system creates the cache with a default [`URLSessionConfiguration`](../foundation/urlsessionconfiguration.md). To change the cache policy, specify the change in [`URLRequest`](../foundation/urlrequest.md), and pass it to [`init(request:scale:transaction:content:)`](asyncimage/init(request_scale_transaction_content_)~d67125.md). To customize the download process in a specific view hierarchy, use [`asyncImageURLSession(_:)`](view/asyncimageurlsession(__)~2d01b6.md) to specify a [`URLSession`](../foundation/urlsession.md). `AsyncImage` uses this session to perform data tasks when downloading the image data.

## Topics

### Loading an image

- [`init(url:scale:)`](asyncimage/init(url_scale_)~09590f.md) — Loads and displays an image from the specified URL.
- [`init(url:scale:content:placeholder:)`](asyncimage/init(url_scale_content_placeholder_)~d12a62.md) — Loads and displays a modifiable image from the specified URL using a custom placeholder until the image loads.

### Loading an image in phases

- [`init(url:scale:transaction:content:)`](asyncimage/init(url_scale_transaction_content_)~f356cf.md) — Loads and displays a modifiable image from the specified URL in phases.

### Loading an image with a URL request

- [`init(request:scale:)`](asyncimage/init(request_scale_)~1c5577.md) — Loads and displays an image from the specified URL load request.
- [`init(request:scale:content:placeholder:)`](asyncimage/init(request_scale_content_placeholder_)~495e47.md) — Loads and displays a modifiable image from the specified URL load request using a custom placeholder until the image loads.
- [`init(request:scale:transaction:content:)`](asyncimage/init(request_scale_transaction_content_)~d67125.md) — Loads and displays a modifiable image from the specified URL load request in phases.

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Loading images asynchronously

- [`AsyncImagePhase`](asyncimagephase.md) — The current phase of the asynchronous image loading operation.
