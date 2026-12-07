---
title: "outputCaptionProviderWithRandomAccess(for:validationDelegate:)"
path: /documentation/avfoundation/avassetreader/outputcaptionproviderwithrandomaccess(for:validationdelegate:)
url: https://developer.apple.com/documentation/avfoundation/avassetreader/outputcaptionproviderwithrandomaccess(for:validationdelegate:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# outputCaptionProviderWithRandomAccess(for:validationDelegate:)

*Instance Method*

Attaches the output to the reader and returns a tuple with an output provider for reading caption groups, and an associated random access controller.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
func outputCaptionProviderWithRandomAccess(for output: AVAssetReaderTrackOutput, validationDelegate: (any AVAssetReaderCaptionValidationHandling)? = nil) -> sending (AVAssetReaderOutput.Provider<AVCaptionGroup>, AVAssetReaderOutput.RandomAccessController)
```

## Parameters

- `output`: The output to be attached to the reader.

## Return Value

A tuple with an output provider for reading caption groups, and an associated random access controller.

## See Also

### Accessing output providers

- [`outputProvider(for:)`](outputprovider(for_)~9c2492.md) — Attaches the output to the reader and returns an output provider for reading sample buffers.
- [`outputProviderWithRandomAccess(for:)`](outputproviderwithrandomaccess(for_)~aaf8fb.md) — Attaches the output to the reader and returns a tuple with an output provider for reading sample buffers, and an associated random access controller.
- [`outputCaptionProvider(for:validationDelegate:)`](outputcaptionprovider(for_validationdelegate_)~ad67d1.md) — Attaches the output to the reader and returns an output provider for reading caption groups.
- [`outputMetadataProvider(for:)`](outputmetadataprovider(for_)~b0a784.md) — Attaches the output to the reader and returns an output provider for reading timed metadata groups.
- [`outputMetadataProviderWithRandomAccess(for:)`](outputmetadataproviderwithrandomaccess(for_)~4b1840.md) — Attaches the output to the reader and returns a tuple with an output provider for timed metadata groups buffers, and an associated random access controller.
