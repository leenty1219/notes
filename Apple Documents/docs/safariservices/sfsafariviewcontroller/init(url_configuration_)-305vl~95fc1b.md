---
title: "init(url:configuration:)"
path: /documentation/safariservices/sfsafariviewcontroller/init(url:configuration:)-305vl
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/init(url:configuration:)-305vl
kind: init
module: Safari Services
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# init(url:configuration:)

*Initializer*

Initializes and configures a Safari view controller that loads the specified URL.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
init(url URL: URL, configuration: SFSafariViewController.Configuration)
```

## Parameters

- `URL`: The URL to navigate to. The URL must use the `http` or `https` scheme.
- `configuration`: The configuration for the new view controller.

## Return Value

A newly created Safari view controller.

## Discussion

Use [`init(url:)`](init(url_)-5kpkn~12d376.md) to initialize an instance with the default configuration. The initializer copies the specified [`SFSafariViewController.Configuration`](configuration-swift.class.md) object, so mutating the configuration after invoking the initializer has no effect on the view controller.

## See Also

### Creating a View Controller

- [`SFSafariViewController.Configuration`](configuration-swift.class.md) — A configuration object that defines how a Safari view controller should be initialized.
- [`init(url:)`](init(url_)-5kpkn~12d376.md) — Initializes a Safari view controller that loads the specified URL.
- [`init(url:entersReaderIfAvailable:)`](init(url_entersreaderifavailable_)-3aatz~7179b5.md) — Initializes a Safari view controller that will load the specified URL, entering Reader mode if Reader mode is requested and available. *(deprecated)*
