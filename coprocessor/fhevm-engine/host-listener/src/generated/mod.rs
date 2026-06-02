//! Generated Solana protocol event decoders from the checked-in Anchor IDL.

pub use zama_host_events::{
    anchor_event_discriminator, decode_anchor_cpi_event, AclAllowedEvent,
    AclRecordBoundEvent, AclSubjectAllowedEvent, DenySubjectUpdatedEvent,
    FheBinaryOpCode, FheBinaryOpEvent, FheRandBoundedEvent, FheRandEvent,
    FheTernaryOpCode, FheTernaryOpEvent, HandleMaterialCommittedEvent,
    HandleMaterialSealedEvent, HostConfigInitializedEvent,
    HostConfigUpdatedEvent, InputVerifiedEvent, PublicDecryptAllowedEvent,
    TrivialEncryptEvent, UserDecryptionDelegationUpdatedEvent, ZamaHostEvent,
    ANCHOR_EVENT_IX_TAG_LE, EVENT_VERSION,
};
