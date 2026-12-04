---
title: "NFCTagReaderSession.Configuration"
path: /documentation/corenfc/nfctagreadersession/configuration
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession/configuration
kind: struct
module: Core NFC
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+"
---

# NFCTagReaderSession.Configuration

*Structure*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+

```swift
struct Configuration
```

## Topics

### Initializers

- [`init(pollingOption:iso7816SelectIdentifiers:feliCaSystemCodes:)`](configuration/init(pollingoption_iso7816selectidentifiers_felicasystemcodes_)~48fac9.md)

### Instance Properties

- [`feliCaSystemCodes`](configuration/felicasystemcodes.md) — List of FeliCa System Codes to be used in tag detection when NFCTagReaderSession is configured with PollingOption.iso18092 option. Entries must be specified in “com.apple.developer.nfc.readersession.felica.systemcodes” in Info.plist; all...
- [`iso7816SelectIdentifiers`](configuration/iso7816selectidentifiers.md) — List of ISO7816 Application Identifiers to be used in tag detection when NFCTagReaderSession is configured with PollingOption.iso14443 and/or PollingOption.pace option. Entries must be specified in “com.apple.developer.nfc.readersession....
- [`pollingOption`](configuration/pollingoption.md) — RF polling types to perform tag discovery.
