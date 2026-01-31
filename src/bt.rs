use std::string::String;
use futures::{StreamExt,pin_mut};

use crate::templates;

// const DEFAULT_DISCOVERY_TRANSPORT: bluer::DiscoveryTransport = bluer::DiscoveryTransport::Auto;

pub enum DeviceState {
    NA,
    Connected,
    Disconnected
}

impl DeviceState {
    pub fn name(&self) -> &str {
        match self {
            Self::NA => "N/A",
            Self::Connected => "Connected",
            Self::Disconnected => "Disconnected"
        }
    }
}

pub struct Device {
    id: String,
    name: String,
    status: DeviceState
}

impl Device {
    pub fn new(id: String, name: String, status: DeviceState) -> Device {
        Device {
            id,
            name,
            status
        }
    }

    pub async fn from(adapter: &bluer::Adapter, address: bluer::Address) -> bluer::Result<Device> {
        let device = adapter.device(address)?;

        let name = device.alias().await?;
        let is_connected = device.is_connected().await?;

        let status = if is_connected {
            DeviceState::Connected
        } else {
            DeviceState::Disconnected
        };


        println!("New Device:       {}", address.to_string());
        println!("    Address type:       {}", device.address_type().await?);
        println!("    Name:               {:?}", device.name().await?);
        println!("    Alias:              {:?}", name);
        println!("    Icon:               {:?}", device.icon().await?);
        println!("    Class:              {:?}", device.class().await?);
        println!("    UUIDs:              {:?}", device.uuids().await?.unwrap_or_default());
        println!("    Paired:             {:?}", device.is_paired().await?);
        println!("    Connected:          {:?}", matches!(status, DeviceState::Connected));
        println!("    Trusted:            {:?}", device.is_trusted().await?);
        println!("    Modalias:           {:?}", device.modalias().await?);
        println!("    RSSI:               {:?}", device.rssi().await?);
        println!("    TX power:           {:?}", device.tx_power().await?);
        println!("    Manufacturer data:  {:?}", device.manufacturer_data().await?);
        println!("    Service data:       {:?}", device.service_data().await?);


        Ok(Device {
            id: address.to_string(),
            name,
            status
        })
    }
}

impl templates::ToTemplateStruct for Device {
    type Output = templates::Device;

    fn to_template_struct(&self) -> templates::Device {
        templates::Device::new(self.id.clone(), self.name.clone(), String::from(self.status.name()))
    }
}

pub struct ScanResult {
    devices: std::vec::Vec<Device>
}

impl templates::ToTemplateStruct for ScanResult {
    type Output = templates::Scan;

    fn to_template_struct(&self) -> templates::Scan {
        let devices = self.devices.iter().map(|d| d.to_template_struct()).collect();
        templates::Scan::new(devices)
    }
}

#[derive(Clone)]
pub struct Manager {
    session: bluer::Session
}

impl Manager {
    pub async fn new() -> bluer::Result<Manager> {
        let session = bluer::Session::new().await?;

        let manager = Manager {
            session
        };

        manager.init().await?;

        Ok(manager)
    }


    pub async fn scan(&self) -> bluer::Result<ScanResult> {
        let adapter = self.session.default_adapter().await?;

        let mut devices = std::vec::Vec::new();

        // let device_events = adapter.discover_devices().await?;
        // pin_mut!(device_events);
        //
        // while let Some(device_event) = device_events.next().await {
        //     if let bluer::AdapterEvent::DeviceAdded(address) = device_event {
        //         let device = Device::from(&adapter, address).await?;
        //         devices.push(device);
        //     }
        // }
        
        let device_addrs = adapter.device_addresses().await?;

        for addr in device_addrs {
            devices.push(Device::from(&adapter, addr).await?);
        }

        Ok(ScanResult {
            devices
        })
    }

    async fn init(&self) -> bluer::Result<()> {
        let adapter = self.session.default_adapter().await?;

        print!("Powering up default adapter");
        adapter.set_powered(true).await.inspect_err(|err| eprintln!("failed to poser up adapter: {err}"))?;

        println!("    Address:                    {}", adapter.address().await?);
        println!("    Address type:               {}", adapter.address_type().await?);
        println!("    Friendly name:              {}", adapter.alias().await?);
        println!("    Modalias:                   {:?}", adapter.modalias().await?);
        println!("    Powered:                    {:?}", adapter.is_powered().await?);
        println!("    Discoverabe:                {:?}", adapter.is_discoverable().await?);
        println!("    Pairable:                   {:?}", adapter.is_pairable().await?);
        println!("    UUIDs:                      {:?}", adapter.uuids().await?);
        println!();
        println!("    Active adv. instances:      {}", adapter.active_advertising_instances().await?);
        println!("    Supp.  adv. instances:      {}", adapter.supported_advertising_instances().await?);
        println!("    Supp.  adv. includes:       {:?}", adapter.supported_advertising_system_includes().await?);
        println!("    Adv. capabilites:           {:?}", adapter.supported_advertising_capabilities().await?);
        println!("    Adv. features:              {:?}", adapter.supported_advertising_features().await?);

        Ok(())
    }
}
