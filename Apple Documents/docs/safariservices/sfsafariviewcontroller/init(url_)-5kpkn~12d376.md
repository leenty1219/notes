---
title: "init(url:)"
path: /documentation/safariservices/sfsafariviewcontroller/init(url:)-5kpkn
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/init(url:)-5kpkn
kind: init
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# init(url:)

*Initializer*

Initializes a Safari view controller that loads the specified URL.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
convenience init(url URL: URL)
```

## Parameters

- `URL`: The URL to navigate to. The URL must use the `http` or `https` scheme.

## Return Value

A newly created Safari view controller.

## See Also

### Creating a View Controller

- [`init(url:configuration:)`](init(url_configuration_)-305vl~95fc1b.md) — Initializes and configures a Safari view controller that loads the specified URL.
- [`SFSafariViewController.Configuration`](configuration-swift.class.md) — A configuration object that defines how a Safari view controller should be initialized.
- [`init(url:entersReaderIfAvailable:)`](init(url_entersreaderifavailable_)-3aatz~7179b5.md) — Initializes a Safari view controller that will load the specified URL, entering Reader mode if Reader mode is requested and available. *(deprecated)*
