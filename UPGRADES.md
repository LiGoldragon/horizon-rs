# 0.28.0 — retire the obsolete hardware fix

The archived HardwareFix layout changes. Consumers of embedded 0.27.2
Horizon rows must use the exact prior reader and a versioned migration;
reopening an old archive with the new types is not an upgrade.

# 0.27.2 — FlowHeartbeat, a user capability

`UserCapability` gains `FlowHeartbeat`, last, so the archived values of the
four earlier capabilities are unchanged. A user's key entry for a node grants
it, as in `[ AgentStack FlowHeartbeat ]`, and the heartbeat then runs for that
user on that node. The projection lists it by name in the user's
`capabilities`. `hasEnabled` gains no boolean for it, so a definition that
does not name it projects exactly as under 0.27.1. A 0.27.1 reader cannot
read a definition or archive that names it. Nothing in the hardware catalogue
changed (j24k, 7wjg).

# 0.27.1 — the catalogue identifies three known silicon vendors

Processor family names the CPU vendor, or the SoC vendor on a board.
The [GMKtec EVO-X2](https://www.gmktec.com/blogs/news/gmktec-unveils-evo-x2-at-computex-2025)
is Amd; the [ROCK64](https://wiki.pine64.org/wiki/ROCK64) is Rockchip;
the [Pi 3 Model B](https://www.raspberrypi.com/products/raspberry-pi-3-model-b/) is Broadcom.
On those models a declaration to the contrary now returns
`HardwareProcessorConflict`. The generic x86-64 model still has no known vendor.
No archive, contract, or per-machine declaration changed. Recompose the
definition with the 0.27.1 catalogue to use these corrected facts.

# 0.27.0 — processor and parts are machine facts

`Hardware` now ends with the installed parts vector followed by
`Option<ProcessorFamily>`. Use `None` when no family is known for the machine;
do not infer a processor from the architecture. A model identity no longer has
a parts vector. Declare an installed part on the actual machine, not on all
nodes that carry its model name. A declared family can match processor rules
even when the model is absent or unlisted. A known model's contradictory
family is a typed `HardwareProcessorConflict`; its architecture conflict
remains `HardwareArchitectureConflict`. Guests never inherit metal fixes.

The projection replaces `needsRpi3bBootParameters` with three effects:
`reservesDmaMemory`, `enablesSerialAndDisplayConsoles` and
`enablesDeviceTreeAudio`. `enablesSoundServer` replaces
`hasModelAudioOutput`. The wake lists and installation-owned resume values
are unchanged. A rule with no criteria matches every metal machine, not a VM.

Horizon 0.25 and 0.26 were staged, not production formats. The production
store transition goes directly from Horizon 0.24 to 0.27 with a distinct
Matrix family version for the changed shape. This library's standalone
artifact reader refuses the two unadopted writers separately:
`UnadoptedHardwarePreview025` for `e53fd406` and
`UnadoptedHardwarePreview026` for `a43bb0d8`. Checked provenance selects
the refusal before any attempt to parse the bytes. These are not alternate
readers for Lojix rows, and no deployment or production count is implied.

# 0.26.0 — parts declared on each computer

The 0.26 preview was a new archived shape. **0.25.0 was never
deployed; no production store holds that format.** The proposed transition at that stage was from
the 0.24 Horizon ABI directly to 0.26; the staged
0.25 writer is not a predecessor. An authenticated standalone artifact from
`e53fd406` returns `UnadoptedHardwarePreview` without probing its bytes.
Archived bytes alone do not attest which writer produced them.

Append an explicit vector of parts to every authored `Hardware` record in both
the generic catalogue and the cluster: `[]` if no additional parts have been
declared. A metal computer can now declare a part independently of its model
and of any other machine. Rules see these parts together with those the
catalogue identifies for its model. A missing or unlisted model uses its known
facts only; no model or device is guessed and no scan runs. A known name on
an architecture for which it has no catalogue entry returns
`HardwareArchitectureConflict` naming that node. Guests do not inherit fixes.
The MS2130 kernel patch remains on its existing CriomOS gate pending evidence.

The following top-level node fields apply equally to each entry of `exNodes`:

- `needsIntelMicrocode`, `usesIntelTools`, `needsAcpiCall`, `usesThinkpadFanControl`, `needsThinkpadThermalGuard`
- `needsSofFirmware`, `needsLinuxFirmware`, `needsRaspberryPiWirelessFirmware`
- `loadsNvme`, `loadsMt7925e`, `loadsThunderbolt`, `loadsSdMod`, `loadsI915`, `loadsUsbStorage`, `loadsRtsxPciSdmmc`
- `usesAmdGpuDriver`, `disablesAmdComputeWaveSaveRestore`, `needsAmdGpuRecovery`, `needsAmdPanelWorkaround`
- `usesIntelVaapiDriver`, `usesIntelMediaDriver`, `needsVplRuntime`
- `disablesThinkpadPowerLed`, `needsMhiBlacklisted`, `needsIpu6Blacklisted`, `disablesAuxMultiplexing`, `disablesEcWakeup`, `needsAcpiGpe6dMasked`
- `needsRpi3bBootParameters`, `disablesXhciPciWake`, `hibernatesOnBattery`, `hasModelAudioOutput`, `suppressesSpuriousWake`

The wake-source vectors are `wakeSuppression.{acpi,pci,ethernet}`. Builder
eligibility is `isDedicatedNixBuilder`. An installation carries nullable
`installation.resume` with `device` and nullable `swapFileOffset`; a Live
node still has no installation. The old draft name
`needsAmdGpuSuspendWorkaround` was inaccurate: disabling CWSR controls AMD
compute wave save/restore, not system suspend.

# 0.25.0 — a hardware library in each proposal

`Compose.{ configuration-path cluster-path hardware-library-path }` takes
three explicit inputs. The reference library is `lib/data/hardware-library.datom`.
The composed `HorizonDefinition` appends that library to its previous two
fields. A proposal is self-contained: projecting it does not read a path
or substitute the catalogue from the running binary.

Each metal node looks up the identity for its authored model and architecture;
a duplicate identity is ambiguous and rejected. Rules select processor family,
product, a variant within a product, parts, generation and HardwareVideo.
The resulting boolean for each fix appears on the node and its peers, with the
ordered ACPI, PCI and Ethernet names for wake suppression. Guests do not
inherit their host’s fixes. Unmatched metal retains its authored facts; no
model is assumed and nothing is scanned. The catalogue does not infer attached
MS2130 units. `isDedicatedNixBuilder` names the same eligibility already used
to build `builderConfigs`.

Append a fourth position to every `Installation`: `None` or
`Some.{ backing-device Option<swap-file-offset> }`. This projects as
`installation.resume`. Live nodes have no installation. Neither a model nor
a disk layout is evidence of a physical swap-file offset; carry a documented
value on its own installation only.

The 0.24 composer and proposals are not interchangeable with this format.
Convert authored data, pass the library in the composer call, and pin the
paired producers and readers together. For standalone artifacts from the two
authenticated older writers, `HorizonArtifact::convert` now takes a
`HardwareLibrary` chosen by its caller; neither writer records a resume target.
This is **not** an upgrade procedure for embedded Lojix Matrix rows: the
consumer needs a separate, versioned migration from its actual previous writer
before it opens that store. Do not install a changed Horizon pin alone.

# 0.24.0 — onto Ethos Zero 36.0.0, Datom Codec 0.40.0 and Protos 0.37.0

Breaking, in the Rust API and in the archived layout of `HorizonDefinition`.
The build pins ethos-zero 36.0.0 (`e6081fcc`), datom-codec 0.40.0 (`740e59ca`)
and protos 0.37.0 (`e1d7e966`), one of each in `Cargo.lock`, and build-base
`a019d3d7`. `lib/ethos/horizon.ethos` writes `⟦T⟧` for every vector, and
`lib/src/generated/horizon.rs` is regenerated from it by the 36.0.0 CLI; the
two frozen writers keep their own types and take only the derive's new name,
`datom_codec::Compositional`, on their 129 derive lines (they have no
generator, so that edit is by hand).

What changes in the schema, by Code Lojix's choices:

- `MotherBoard` and the `Hardware` position that held it are gone:
  `Hardware.{ Integer Option<ModelName> Option<Integer> Option<Integer>
  Option<Location> }`. Every Hardware text drops its third element
  (`{ 4 Some.rock64 None None None }`); `HardwareView.motherboard` stays in
  the projection and is always `null`, so the projected JSON is unchanged.
- `DomainProvider.( Cloudflare )`, `SiteRenderer.( MarkdownStatic )` and
  `PersonaCapability.( GitoliteServer )` are open enums. Their text is as it
  was (`Cloudflare`, `MarkdownStatic`, `PersonaDevelopment.[ GitoliteServer ]`),
  and they now also read any uncapitalized camel word; a capitalized word that
  is not a fixed variant is refused. Each Rust enum gains an `Added` arm.
  Projection names are borrowed from the value, so `Named::name` returns
  `&str`; a minted word projects as itself. CriomOS reads the same strings.
- `CompositionCommand.( Compose.CompositionRequest )` is an open enum that
  carries the request; `Compose.{ configuration cluster }` reads and prints
  as before. A minted word of a carried open enum has no text form yet
  (`CarriedMintHasNoForm`), so `weaving` and `weaving.{ /a /b }` are refused
  when read; `horizon-compose` still refuses the `Added` arm, exit 2, before it
  reads any file.
- Every scalar head (`NodeName.String`, `Percent.Integer`, `Master.NodeName`,
  and the vector heads `Capabilities`, `Users`, `Domains` and the like) is now
  a tuple newtype, not an alias: `NodeName("zeus".into())`, `.0` to read it,
  `Capabilities(vec![..])`. The text is unchanged.

The archived layout of `HorizonDefinition` changes (the removed position and
the three open enums), which makes this a Lojix Matrix format change. Lojix
takes it in its own version, after h19y, with a frozen writer for the 0.23.2
layout (`writer_021`) and an upgrade that reads the old rows; horizon-rs
itself carries no upgrade for it. signal-lojix and meta-signal-lojix pin this
release, and Lojix moves with them.

Do not read a row archived by an older Horizon with the new layout. Horizon's
own two frozen artifact readers (writers 019 and 020) still read their six
positions and convert, dropping the motherboard and keeping its peers in order.

To deploy: pin `horizon-lib` and `horizon-cli` at 0.24.0, build with the three
pins above, write `⟦T⟧` for vectors and `Compositional` in your own contracts,
construct heads with their newtype, and match the `Added` arm of the four open
enums. Before the new composer reads them, rewrite every authored Hardware in
the catalogue **and** the cluster definition, dropping its third position even
where it is `None`: `{ 4 Some.rock64 None None None None }` becomes
`{ 4 Some.rock64 None None None }`.

# 0.23.2 — reject duplicate media-center startup policies

A node may declare at most one `MediaCenter` capability. Composition rejects
duplicate declarations, whether their startup policies agree or conflict.
One declaration or none remains valid.

# 0.23.1 — built on build-base

The flake builds from build-base: every crate is its own derivation from the
committed `Cargo.nix` (with `crate-hashes.json`), and nixpkgs, the toolchain
and the crate builds are build-base's, shared with every active repository.
The only flake input is the bare `github:LiGoldragon/build-base`. The gate is
`checks.default`: `horizon-lib` and `horizon-cli` (their tests, compiled by
clippy-driver under `-D warnings`), `cargo-nix`, `fmt`, and the two law
checks. `packages.default` still carries `bin/horizon-cli` and
`bin/horizon-compose`; `packages.horizon-compose` and `apps.horizon-compose`
remain. `rust-toolchain.toml` and the crane metadata are gone. The library and
its schema are unchanged from 0.23.0 apart from one collapsed `if`.

# 0.23.0 — memory ceiling, battery care, media center, and booleans for Nix

Three node capabilities are appended to the authored `NodeCapability`, after
Headroom, and each may be declared once on a node:

- `MemoryCeiling.{ UserShare SystemShare }`, in percent, each in 1..=99 and
  their sum below 100. The node exposes `node.memoryCeiling` as
  `{ userShare, systemShare }`, which CriomOS's memory ceiling reads; an
  absent declaration emits nothing and CriomOS keeps its default.
- `BatteryCare.{ Resume Limit FullEvery }`: percents with
  `0 < Resume < Limit <= 100`, and days with `FullEvery >= 1`. The node
  exposes `node.batteryCare` as `{ resume, limit, fullEvery }`.
- `MediaCenter.{ AtBoot | ByHand }`. The capability is
  `{ kind = "mediaCenter"; startup = "AtBoot" | "ByHand"; }`.

`UserCapability` gains `NexusDevelopment`, appended after StableCodex.

What Nix receives gains a boolean for every capability under its own name,
so that Nix tests nothing against a list:

- `node.behavesAs` names every node capability, the three new ones
  included, beside the machine facts `bareMetal`, `virtualMachine` and `iso`.
- `user.hasEnabled` holds `agentStack`, `codexCandidate`, `stableCodex` and
  `nexusDevelopment` for the user's entry on the viewpoint node, all false
  when the user has none.
- `node.sizeAtLeast` and `user.sizeAtLeast` hold `min`, `medium`, `large`
  and `max`: whether the size reaches each magnitude.

`node.capabilities`, `node.size`, `user.capabilities` and `user.size` are
still projected as before, so a consumer moves to the booleans when it
likes. Every addition is appended: the archived `NodeCapability` keeps its
26-byte footprint and the earlier discriminants, so updated readers read
the previous authored archives and older readers cannot read a definition
that uses the new variants. The projected `Node` and `User` archives have
new fields and are regenerated from the authored definition.

# 0.22.0 — declare a node's collection headroom

`Headroom.{ Low High }` is optional. Both watermarks are in GiB and each node
may name one pair with `0 < Low < High`. The selected node exposes
`node.headroom` as `{ low, high }` and includes the capability in
`node.capabilities`. An absent declaration emits neither and sets no policy.
The data, not Horizon, supplies the two watermarks.

Headroom is appended to the authored `NodeCapability` enum. Its payload fits
the existing archive footprint and preserves the earlier discriminants.
Updated readers can still read the previous authored archives; older readers
cannot read a definition containing Headroom. The portable **projected**
`Node` archive has a new field and must be regenerated from the authored
definition. This is not a converter for Lojix rows or for unknown writers.
The explicit 0.19/0.20 standalone conversions remain available.

# 0.21.1 — convert known standalone Horizon artifacts

`horizon_lib::artifacts` converts complete definitions from the exact
0.19.0 writer `8336cb6b2477f08dd2595486cac338a04e9d4f22` or exact
0.20.0 writer `f5a3286e9a1c551c930db6d2baa410f043452441`. The caller
authenticates the writer and encoding and binds them to the complete input
bytes before conversion. The selected frozen reader handles Datom or
checked rkyv, and maps the resulting value into the unchanged canonical
definition. The conversion never writes the input.

0.19.0 keeps battery, wired and synchronization data and maps
`Ondyfaind` to `Undefined`. 0.20.0 keeps `Center` as `Center`,
adds an empty synchronization vector to each user and adds no battery
policy. Read the resulting canonical artifact with the ordinary readers;
those readers do not try legacy schemas. This does not convert Lojix
rows or Signal frames.

# 0.21.0 — restore the running battery and synchronization schema

Restore the battery policy and user synchronization from the running
Horizon 0.19.0 (`8336cb6`) without reverting the wired-repair capabilities
or the `Undefined` motherboard spelling on main. Battery policy is optional,
validates strictly descending thresholds, and projects as `batteryPowerPolicy`;
user synchronization is the final vector on the authored user record. The
master's key must be authorized by the exact projected replica account;
a replica need not have an identity of its own.

The restored enum order and user record match the running 0.19.0 schema, not
the 0.20.0 archive shape. Equal archived enum size does not preserve tag
meanings. Do not read a 0.20.0 archive as the restored schema. A 0.20.0 Datom
user needs an explicit final synchronization vector. Convert an old
`Ondyfaind` Datom token to `Undefined` where applicable; no alias is added.
A Horizon archive check is not a Lojix Matrix reader or migration proof.

# 0.20.0 — forward-port the wired repair capabilities

This current-main release forward-ports only the two additive capabilities
from the live-compatible 0.18/0.19 producer line:

```ethos
RouterUsbParentPowerIdentity.{ PciControllerAddress Integer UsbVendorId UsbProductId UsbDeviceRevision UsbSerialNumber }
NodeCapability.[ … RouterUsbParentPowerOn.Vector<RouterUsbParentPowerIdentity> PreferredWiredInternet.Interface ]
```

Both variants are appended to main's existing capability enum. The USB policy
requires one router-scoped, nonempty vector of canonical physical identities;
the wired preference requires at most one literal-safe Linux interface name.
They project as `routerUsbParentPowerOn` and `preferredWiredInternet`.

The vector and string payloads are smaller than main's existing largest
variant, preserving `NodeCapability` and its rkyv archive size and alignment.
Existing main definitions and archives decode unchanged. The version advances
past the live-compatible 0.18/0.19 releases without importing their unrelated
branch history.

# Upgrades

## 0.17.0 to 0.17.1

A revision; no type changes. The `isGitServer` gate drops its requirement
that the node hold its base public keys. A Git server needs its SSH host
key, which every node carries, and nothing of the nix signing key or the
Yggdrasil key, so a `GitServer` node without them now projects
`isGitServer` true, and `gitServerDomain` follows. The gate is the
capability present on an online, fully trusted node. `isNixCache` and the
other gates are unchanged.

Migration: none. Consumers repin this revision to serve Git from a node that
lacks the nix and Yggdrasil keys.

## 0.16.0 to 0.17.0

A node capability names the cluster's own Git server:

```ethos
NodeCapability.[ … UsbDownlink.{ Ipv4Cidr } GitServer.NoSettings ]
```

A node carries it as `GitServer.{}`. It projects as
`{ "kind": "gitServer" }`, and the node gains two derived fields:
`isGitServer`, true when the capability is present and the node is online
and fully trusted (0.17.1 drops the base-public-keys requirement the gate first
carried), and `gitServerDomain`, `git.<cluster>.<suffix>` on that node and `null`
elsewhere. The name is the cluster's, not the node's, since one node serves
it. Existing records decode unchanged.

Migration: none for existing definitions. Signal contracts that carry
`HorizonDefinition` (signal-lojix, meta-signal-lojix) and Lojix must repin
this revision before a cluster definition naming `GitServer` is submitted.

## 0.15.0 to 0.16.0

Two facts the Nix code hardwired move into the cluster definition.

The OpenCode testing capability names its owner, the user who runs the
node's OpenCode server and owns its password secret:

```ethos
NodeCapability.[ … OpenCodeTesting.UserName … ]
```

Every `OpenCodeTesting.{}` record gains the owner: `OpenCodeTesting.{}`
becomes `OpenCodeTesting.li`. The empty form no longer decodes. The
projected capability carries it:

```json
{ "kind": "openCodeTesting", "owner": "li" }
```

A user's capabilities gain a third variant:

```ethos
UserCapability.[ AgentStack CodexCandidate StableCodex ]
```

`StableCodex` means the user's Codex client on that node is the stable core
package, and the user's next Codex home is never seeded from `~/.codex`. It
projects by name, as the others do: `"capabilities": [ "StableCodex" ]`.
Existing records decode unchanged.

Migration: edit every `OpenCodeTesting.{}` in the cluster definition to name
its owner, and add `StableCodex` to the entries of each user whose Codex is
the stable core package. Signal contracts that carry `HorizonDefinition`
(signal-lojix, meta-signal-lojix) and Lojix must repin this revision before a
cluster definition in the new form is submitted.

## 0.14.0 to 0.15.0

A user's per-node entry gains a fourth position, the capabilities that user
has on that node:

```ethos
UserCapability.[ AgentStack CodexCandidate ]
UserPubKey.{ NodeName SshPubKey Keygrip Vector<UserCapability> }
```

`AgentStack` means the user runs the agent stack on that node (Curriculum,
Flow Nexus, the Codex servers); `CodexCandidate` means the codex-next
candidate server runs for that user on that node.

Every `UserPubKey` record gains this fourth position, written `[]` when
empty: `{ zeus AAAA… 9621… }` becomes `{ zeus AAAA… 9621… [] }`, or
`{ zeus AAAA… 9621… [ AgentStack ] }`. The three-position form no longer
decodes.

The projection carries it in two places. Each `publicKeys` entry gains
`capabilities`, the entry's variant names; the user gains `capabilities`,
those of the entry whose node is the viewpoint node, `[]` when there is
none (resolved the way `hasPublicKey` is):

```json
{ "publicKeys": [ { "node": "zeus", "ssh": "…", "keygrip": "…",
                    "capabilities": [ "AgentStack" ] } ],
  "hasPublicKey": true,
  "capabilities": [ "AgentStack" ] }
```

Migration: append `[]` (or the node's capabilities) to every `UserPubKey`
record in the cluster definition. Signal contracts that carry
`HorizonDefinition` (signal-lojix, meta-signal-lojix) and Lojix must repin
this revision before a cluster definition in the new form is submitted.

## 0.13.0 to 0.14.0

The producer chain repins to ethos-zero 16.0.0 and the 0.32.2 substrate:
`ethos-zero` `c2653dd82adbdb1f1f2f654405c6620e0d06fd58` (16.0.0, was
`4bf73cae…` / 10.0.0), `datom-codec` `4dff16b4f7412febc3b71aac8b49680cd20988cb`
(0.32.2, was `09e2a9d5…` / 0.31.0, still with `rkyv`) and `protos`
`15b41da8f2579e73ead59bc0c2b97529b8ac32d3` (0.32.2, was `1febca78…` / 0.31.0).
`src/generated/horizon.rs` is regenerated: options are written
`std::option::Option` and every item carries `#[rustfmt::skip]`. No field,
variant or archived layout changed.

What breaks is the trait identity under `datom`: every Horizon type now
implements datom-codec 0.32.2's `Datomizable` and `Composing`, not 0.31's. A
consumer that holds a Horizon type in a datomized position (signal-lojix,
meta-signal-lojix, Lojix) must repin this revision together with datom-codec
and protos 0.32.2 in one step; mixing the two leaves Cargo with two
datom-codecs whose traits do not meet.

protos 0.32 prints vertically through `Textualizable::textualize`.
`horizon-compose` now prints through `Compactable::compact`, so
`horizon-definition.datom` stays one line, as it was. The contract test
requires the `datom` feature; a new `archive_roundtrip` test runs with and
without it.

## 0.12.0 to 0.13.0

This release carries three cluster-data additions, all breaking the text
form of existing records that use them.

The two tailnet capabilities now carry the data their consumers need, so a
tailnet is fully declared by cluster data:

```ethos
CertificateAuthority.String
TlsCertificateReference.{ SecretName }
TlsKeyReference.{ SecretName }
TailnetClient.SecretReference
TailnetController.{ Option<CertificateAuthority> TlsCertificateReference TlsKeyReference }
```

- `TailnetClient` names the sops secret holding that node's reusable
  Headscale preauth key: `TailnetClient.{ tailnetPreauthKeyOuranos }`.
- `TailnetController` carries the base64 DER of the public cluster CA
  certificate (`None` until the CA is minted) and names the two sops secrets
  holding the control server's TLS certificate and private key:
  `TailnetController.{ Some.MII… { headscaleTlsCertificate } { headscaleTlsKey } }`.

Every node's projection shows every other node's capabilities, so a client
reads the controller's CA and domain name from `exNodes`. The projected views
are `{ kind = "tailnetClient"; preauthKeyReference = …; }` and
`{ kind = "tailnetController"; certificateAuthority = … or null;
tlsCertificateReference = …; tlsKeyReference = …; }`.

`RouterInterfaces` gains a required eighth field, `CountryCode` (ISO 3166-1
alpha-2, e.g. `MX`), the regulatory country for the router's radios. It
projects as `routerInterfaces.country`.

A new capability `UsbDownlink.{ Ipv4Cidr }` declares USB-downlink Internet
propagation: the integrated NIC is the uplink, every USB Ethernet NIC is a
downlink selected by bus role, and the CIDR is the IPv4 network served on
the downlinks (`UsbDownlink.{ 10.44.0.0/24 }`). It projects as
`{ kind = "usbDownlink"; ipv4Network = "10.44.0.0/24"; }`.

Migration: every `RouterInterfaces` record appends its country code. The
bare `TailnetClient.{}` and `TailnetController.{}` forms no
longer decode. Every tailnet node must name its preauth key secret, and the
controller must name its TLS secrets. Signal contracts that carry
`HorizonDefinition` (signal-lojix, meta-signal-lojix) and Lojix must repin
this revision before a cluster definition in the new form is submitted.

## 0.10.1 to 0.11.0

The producer chain repins to the arity-split substrate: `datom-codec`
`6dccc76b75918a91d3370a9d4fe88aa7dd567876` (0.27.0, was `627db67f2655…` /
0.26.3) and `ethos-zero` `b232d35e03011161fe7ec9129ad99a9914413348` (9.0.0,
was `de3d9928b156…` / 8.0.1). `protos` is unchanged at
`171b21f65337983ab624b7b906397a4f1f92c5a3` (0.30.1). Horizon declares no
`signal` dependency, so that repin does not apply here.

`datom-codec` 0.27.0 gives arity back to `Compositional` — it now carries
`const ARITY` and `from_positions`, and names the kind a datom composes into
`Composing`. `ethos-zero` 9.0.0 emits the renamed derive, so every committed
ethos-zero-generated file changed: `lib/src/generated/horizon.rs` no longer
wraps its `#[cfg_attr(feature = "datom", derive(...))]` onto four lines and
now derives `datom_codec::Composing` in place of `datom_codec::Compositional`.
`lib/build.rs` asserts the regeneration is byte-identical to the committed
file on every build.

This is a breaking change to Horizon's own public Rust surface: the
`datom`-feature derive on every generated type changes name, and
`horizon_lib::DatomDecoding`'s supertrait bound moves from
`datom_codec::Compositional` to `datom_codec::Composing`. A consumer naming
`datom_codec::Compositional` against a Horizon generated type, or bounding
against it directly, must move to `datom_codec::Composing`. The Datom wire
form and the authored contract are unchanged.

## 0.10.0 to 0.10.1

The producer chain settles on its final heads: `protos`
`171b21f65337983ab624b7b906397a4f1f92c5a3` (0.30.1), `datom-codec`
`627db67f2655efd9f786864009955005fd8ab2ad` (0.26.3), `ethos-zero`
`de3d9928b156f2e1a92d060b7817af201abfdbef` (8.0.1). No authored type, no Datom
wire form and no Rust surface changed: `lib/src/generated/horizon.rs`
regenerates byte-identical under ethos-zero 8.0.1, which `lib/build.rs` asserts
on every build.

`Cargo.lock` also collapses to one revision of each of our crates. It had
carried two `datom-codec` 0.25.7 entries — the one this crate pinned and a
second, `f2cc06858d38a4028c928d33323a6d682e7c222f`, reached through
ethos-zero 6.1.6. A consumer taking this revision inherits a single codec.

Consumers repin the revision and change nothing else.

## 0.9.0 to 0.10.0

Horizon's production Rust now homes every verb in a trait: `lib/src` and
`cli/src` carry no module-level free function but `fn main`, and no inherent
`impl` block. Two Nix checks, `no-free-functions` and `no-inherent-methods`,
enforce this. Nothing about the Datom wire form, the authored contract, or the
projected JSON changed; only the Rust surface moved.

Mechanical consumer migration:

- `horizon_lib::decode(text)` becomes `HorizonDefinition::decode(text)`,
  `horizon_lib::decode_configuration(text)` becomes
  `HorizonConfiguration::decode(text)`, `horizon_lib::decode_cluster(text)`
  becomes `ClusterDefinition::decode(text)`, and
  `horizon_lib::decode_composition_request(text)` becomes
  `CompositionCommand::decode(text)`. All four are the one method of the new
  `horizon_lib::DatomDecoding` trait, which must be in scope; each document
  kind carries its own `DatomDecoding::BUDGET`.
- `horizon_lib::compose(configuration, cluster)` becomes
  `configuration.compose(cluster)`, the one method of the new
  `horizon_lib::Composing` trait on `HorizonConfiguration`.
- `HorizonDefinition::resolve` and `HorizonDefinition::project` are no longer
  inherent. They are the two methods of the new `horizon_lib::Projecting`
  trait; call sites are unchanged, but the trait must be in scope. A consumer
  importing `horizon_lib::*` needs no edit; one naming
  `use horizon_lib::HorizonDefinition;` must add `Projecting`.
- `horizon_lib::NodeDefinitions` names the `BTreeMap<String, NodeDefinition>`
  that `ResolvedCluster::nodes` has always been; the field's type is
  unchanged.

Signatures, error variants, and every generated and view type are unchanged.

## 0.8.0 to 0.9.0

`NodeDefinition` gains a trailing optional `FixedLocation` value. Migrate every
authored node by appending `None`, except nodes with a deliberate static
GeoClue override, which append `Some.{ latitude longitude altitude accuracy }`.
Latitude and longitude are Decimal degrees; altitude and accuracy are Decimal
metres. This is an operator-declared fixed city position, not a measured device
position.

Publish the Horizon revision and update every direct `horizon-lib` consumer
before supplying a migrated definition to Lojix. The active 0.21 Lojix route
accepts only an externally composed `horizon-definition.datom`; legacy
`proposal.datom` is not that artifact and must not be used as a substitute.

## 0.7.0 — Current structural Datom stack

- Migrates the authored Horizon Library contract to Ethos Zero 6.1.6 and its named generated fields.
- Replaces the retired Protos text wrapper and direct textualization with the explicit Datom → Protos → text conversion chain.
- Pins Protos 0.29.1 and Datom 0.25.6 while preserving Horizon definition validation and projection behavior.

## 0.6.0 — Datom composition and node definitions

This release replaces the legacy `ClusterProposal`/Datomic API with generated
Datom `HorizonConfiguration`, `ClusterDefinition`, and `HorizonDefinition`.
Publish the external configuration and cluster definition as separate pinned
inputs, materialize `horizon-definition.datom` with `horizon-compose`, then
have consumers decode that one file and call `HorizonDefinition::project`.

Existing `MachineSpecies::Pod` data must migrate to `VirtualMachine` with a
`Cluster` host choice. Do not migrate it to Container. Persistent layout goes
only in `Installation`; Live nodes retain environment/network/key/capability
facts without disk layout.
