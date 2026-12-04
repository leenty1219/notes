---
title: "deletesFileUponFailure"
path: /documentation/foundation/nsurldownload/deletesfileuponfailure
url: https://developer.apple.com/documentation/foundation/nsurldownload/deletesfileuponfailure
kind: property
module: Foundation
platforms: "macOS 10.2+"
---

# deletesFileUponFailure

*Instance Property*

Returns whether the receiver deletes partially downloaded files when a download stops prematurely.

**Availability:** macOS 10.2+

```swift
var deletesFileUponFailure: Bool { get set }
```

## Return Value

[`true`](../../swift/true.md) if partially downloaded files should be deleted when a download stops prematurely, [`false`](../../swift/false.md) otherwise. The default is [`true`](../../swift/true.md).

## See Also

### Resuming partial downloads

- [`canResumeDownloadDecoded(withEncodingMIMEType:)`](canresumedownloaddecoded(withencodingmimetype_)~d6b00a.md) — Returns whether a URL download object can resume a download that was decoded with the specified MIME type.
- [`init(resumeData:delegate:path:)`](init(resumedata_delegate_path_)~a8e1d3.md) — Returns an initialized NSURLDownload object that will resume downloading the specified data to the specified file and begins the download. *(deprecated)*
- [`resumeData`](resumedata.md) — Returns the resume data for a download that is not yet complete.
