---
title: "init(url:entersReaderIfAvailable:)"
path: /documentation/safariservices/sfsafariviewcontroller/init(url:entersreaderifavailable:)-3aatz
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/init(url:entersreaderifavailable:)-3aatz
kind: init
module: Safari Services
platforms: "iOS 9.0+ (deprecated 11.0), iPadOS 9.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# init(url:entersReaderIfAvailable:)

*Initializer*

Initializes a Safari view controller that will load the specified URL, entering Reader mode if Reader mode is requested and available.

**Availability:** iOS 9.0+ (deprecated 11.0), iPadOS 9.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
init(url URL: URL, entersReaderIfAvailable: Bool)
```

## Parameters

- `URL`: The URL to navigate to. The URL must use the `http` or `https` scheme.
- `entersReaderIfAvailable`: On output, [`true`](../../swift/true.md) if Reader mode should be entered automatically when it is available for the webpage; otherwise, [`false`](../../swift/false.md).

## Return Value

A newly created Safari view controller.

## Discussion

`entersReaderIfAvailable` applies only to the first page loaded.

## See Also

### Creating a View Controller

- [`init(url:configuration:)`](init(url_configuration_)-305vl~95fc1b.md) — Initializes and configures a Safari view controller that loads the specified URL.
- [`SFSafariViewController.Configuration`](configuration-swift.class.md) — A configuration object that defines how a Safari view controller should be initialized.
- [`init(url:)`](init(url_)-5kpkn~12d376.md) — Initializes a Safari view controller that loads the specified URL.
