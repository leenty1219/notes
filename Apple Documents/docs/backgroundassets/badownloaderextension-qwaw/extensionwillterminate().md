---
title: "extensionWillTerminate()"
path: /documentation/backgroundassets/badownloaderextension-qwaw/extensionwillterminate()
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/extensionwillterminate()
kind: method
module: Background Assets
platforms: "iOS 16.1+ (deprecated 16.4), iPadOS 16.1+ (deprecated 16.4), Mac Catalyst 16.1+ (deprecated 16.4), macOS 13.0+ (deprecated 13.3), visionOS 2.4+ (deprecated 2.4)"
---

# extensionWillTerminate()

*Instance Method*

This method may be called shortly before the extension is terminated.

**Availability:** iOS 16.1+ (deprecated 16.4), iPadOS 16.1+ (deprecated 16.4), Mac Catalyst 16.1+ (deprecated 16.4), macOS 13.0+ (deprecated 13.3), visionOS 2.4+ (deprecated 2.4)

```swift
func extensionWillTerminate()
```

## Discussion

This method is invoked if all extension callbacks have returned or if the extension has run over it’s alotted runtime. This callback provides a last chance to tidy up state before process termination.

> **Warning**
>
> This method is advisory only, there will be instances where the extension is terminated before this method is invoked. Do not rely on this method being invoked before the extension is terminated.

## Default Implementations

### BADownloaderExtension Implementations

- [`extensionWillTerminate()`](extensionwillterminate()-236ac.md)

## See Also

### Reacting to extension events

- [`extensionWillTerminate()`](extensionwillterminate()-236ac.md)
