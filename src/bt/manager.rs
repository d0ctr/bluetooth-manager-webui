use super::device::Device;
use futures::{Stream,StreamExt};
use std::sync::Arc;

#[derive(Clone)]
pub struct Manager {
    session: bluer::Session,
    // device_events: Option<Arc<Sized + dyn Stream<Item = (bool,Device)>>>
}

pub struct ScanResult {
    devices: std::vec::Vec<Device>,
}

impl ScanResult {
    pub fn devices(&self) -> &std::vec::Vec<Device> {
        &self.devices
    }
}

impl Manager {
    pub async fn new() -> bluer::Result<Self> {
        let session = bluer::Session::new().await?;

        let manager = Self {
            session,
            // device_events: None
        };

        manager.init().await?;

        Ok(manager)
    }

    pub async fn scan(&self) -> bluer::Result<ScanResult> {
        let adapter = self.session.default_adapter().await?;

        let mut devices = std::vec::Vec::new();

        let device_addrs = adapter.device_addresses().await?;

        for addr in device_addrs {
            let device = adapter.device(addr)?;

            if device.rssi().await?.is_none() {
                continue;
            }

            let device = Device::from_device(device).await?;

            devices.push(device);
        }

        devices.sort_by_key(|d| d.signal_strength().unwrap_or(i16::min_value()));

        Ok(ScanResult { devices })
    }

    pub async fn discover_devices(&self) -> Option<impl Stream<Item = (bool, Device)> + use<>> {
        let adapter = self.session.default_adapter().await;
        let adapter = if let Err(err) = adapter {
            eprintln!("error strarting device discover: couldn't acquire adapter: {err}");
            return None;
        } else {
            adapter.unwrap()
        };

        let device_events = adapter.discover_devices().await;
        let device_events = if let Err(err) = device_events {
            eprintln!("device discovery failed, unexpected err {err}");
            return None;
        } else {
            device_events.unwrap()
        };

        let adapter = Arc::new(adapter);

        let device_events = device_events
            .map(move |event| (adapter.clone(), event))
            .then(async |(adapter, event)| {
                let (add, address) = if let bluer::AdapterEvent::DeviceAdded(address) = event {
                    Some((true, address))
                } else if let bluer::AdapterEvent::DeviceRemoved(address) = event {
                    Some((false, address))
                } else {
                    None
                }?;

                println!(
                    "Device {}: {address}",
                    if add { "added" } else { "removed" }
                );

                if !add {
                    // we can't actually get a removed device
                    return None;
                }

                let device = Device::from_address(&adapter, address).await.map_or_else(
                    |err| { eprintln!("error formatting device: {err}"); None },
                    |d| Some(d)
                )?;

                Some((add, device))
            })
            .filter(|e| futures::future::ready(e.is_some()))
            .map(|e| e.unwrap());

        Some(device_events)
    }

    async fn init(&self) -> bluer::Result<()> {
        let adapter = self.session.default_adapter().await?;

        print!("Powering up default adapter");
        adapter
            .set_powered(true)
            .await
            .inspect_err(|err| eprintln!("failed to poser up adapter: {err}"))?;

        // let _ = print_adapter(&adapter).await?;

        Ok(())
    }
}

async fn print_adapter(adapter: &bluer::Adapter) -> bluer::Result<()> {
    println!(
        "    Address:                    {}",
        adapter.address().await?
    );
    println!(
        "    Address type:               {}",
        adapter.address_type().await?
    );
    println!("    Friendly name:              {}", adapter.alias().await?);
    println!(
        "    Modalias:                   {:?}",
        adapter.modalias().await?
    );
    println!(
        "    Powered:                    {:?}",
        adapter.is_powered().await?
    );
    println!(
        "    Discoverabe:                {:?}",
        adapter.is_discoverable().await?
    );
    println!(
        "    Pairable:                   {:?}",
        adapter.is_pairable().await?
    );
    println!(
        "    UUIDs:                      {:?}",
        adapter.uuids().await?
    );
    println!();
    println!(
        "    Active adv. instances:      {}",
        adapter.active_advertising_instances().await?
    );
    println!(
        "    Supp.  adv. instances:      {}",
        adapter.supported_advertising_instances().await?
    );
    println!(
        "    Supp.  adv. includes:       {:?}",
        adapter.supported_advertising_system_includes().await?
    );
    println!(
        "    Adv. capabilites:           {:?}",
        adapter.supported_advertising_capabilities().await?
    );
    println!(
        "    Adv. features:              {:?}",
        adapter.supported_advertising_features().await?
    );

    Ok(())
}
