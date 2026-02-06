#[derive(Clone)]
pub enum DeviceState {
    NA,
    Paired,
    Connected,
    Disconnected
}

impl DeviceState {
    pub fn name(&self) -> &str {
        match self {
            Self::NA => "N/A",
            Self::Paired => "Paired",
            Self::Connected => "Connected",
            Self::Disconnected => "Disconnected"
        }
    }
}

#[derive(Clone)]
pub struct Device {
    id: String,
    name: String,
    state: DeviceState,
    signal_strength: Option<i16>
}

impl Device {
    pub async fn from_address(adapter: &bluer::Adapter, address: bluer::Address) -> bluer::Result<Self> {
        let device = adapter.device(address)?;

        Self::from_device(device).await
    }

    pub async fn from_device(device: bluer::Device) -> bluer::Result<Self> {
        let name = device.alias().await?;
        let is_connected = device.is_connected().await?;
        let is_paired = device.is_paired().await?;
        let signal_strength = device.rssi().await?;

        let state = if is_connected {
            DeviceState::Connected
        } else if is_paired {
            DeviceState::Paired
        } else {
            DeviceState::Disconnected
        };

        // let _ = print_device(&device).await?;

        Ok(Self {
            id: device.address().to_string(),
            name,
            state,
            signal_strength
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn state(&self) -> &DeviceState {
        &self.state
    }

    pub fn signal_strength(&self) -> &Option<i16> {
        &self.signal_strength
    }
}

async fn print_device(device: &bluer::Device) -> bluer::Result<()> {
        println!("Device:       {}", device.address().to_string());
        println!("    Address type:       {}", device.address_type().await?);
        println!("    Name:               {:?}", device.name().await?);
        println!("    Alias:              {:?}", device.alias().await?);
        println!("    Icon:               {:?}", device.icon().await?);
        println!("    Class:              {:?}", device.class().await?);
        println!("    UUIDs:              {:?}", device.uuids().await?.unwrap_or_default());
        println!("    Paired:             {:?}", device.is_paired().await?);
        println!("    Connected:          {:?}", device.is_connected().await?);
        println!("    Trusted:            {:?}", device.is_trusted().await?);
        println!("    Modalias:           {:?}", device.modalias().await?);
        println!("    RSSI:               {:?}", device.rssi().await?);
        println!("    TX power:           {:?}", device.tx_power().await?);
        println!("    Manufacturer data:  {:?}", device.manufacturer_data().await?);
        println!("    Service data:       {:?}", device.service_data().await?);

        Ok(())
}
