use bollard::Docker;
use bollard::models::{ContainerCreateBody, HostConfig};
use bollard::query_parameters::{CreateContainerOptions, StartContainerOptions, CreateImageOptions, ListNetworksOptions, RemoveContainerOptions, WaitContainerOptions};
use futures::StreamExt;
use anyhow::Context;
use subxt::events::EventDetails;
use subxt::{OnlineClient, PolkadotConfig};
use bollard::auth::DockerCredentials;
use std::env;
use bollard::models::NetworkCreateRequest;

// 1. Generate the API interface from your blockchain's metadata
// (You need to have a metadata.scale file in your project root for this to compile)
#[subxt::subxt(runtime_metadata_path = "metadata.scale")]
pub mod api {}

// 2. Define the data structure for your docker job
#[derive(Debug)]
pub struct DeploymentRequest {
    pub image: String,
    pub cpu_cores: u32,
    pub ram_mb: u32,
}

// 3. The main async loop
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the .env file into the system's environment variables
    dotenvy::dotenv().ok();

    // Connect to Docker Daemon
    let docker = Docker::connect_with_local_defaults().unwrap();

    // NEW: Ensure the secure network exists before doing anything else!
    if let Err(e) = ensure_isolated_network(&docker).await {
        eprintln!("🚨 Failed to setup Docker network: {}", e);
        return Err(e.into());
    }
    
    // Connect to your local Substrate node
    let rpc_url = env::var("RPC_URL").unwrap_or_else(|_| "ws://127.0.0.1:9944".to_string());
    println!("🔌 Connecting to Substrate node at: {}", rpc_url);
    let client = OnlineClient::<PolkadotConfig>::from_url(&rpc_url).await?;
    
    println!("👂 Listening for DeploymentRequested events...");
    let mut blocks = client.blocks().subscribe_finalized().await?;

    while let Some(block) = blocks.next().await {
        let block = block?;
        let events = block.events().await?;

        // Filter for your specific event
        for event in events.iter() {
             if let Ok(deployment) = parse_deployment_event(&event?) {
                 println!("🚀 New Job Received: {}", deployment.image);
                 
                 // Trigger the Docker Workload
                //  run_container(&docker, &deployment).await?;
                if let Err(e) = run_container(&docker, &deployment).await {
                    // print the error gracefully
                    eprintln!("Failed to process job for {}: {:#}", deployment.image, e);

                    // skip the rest of this job and keep the node running!
                    continue;
                }
                println!("✅ Job completed successfully!");
             }
        }
    }
    Ok(())
}

// 4. The parser function
fn parse_deployment_event(
    event: &EventDetails<PolkadotConfig>
) -> Result<DeploymentRequest, Box<dyn std::error::Error>> {
    
    if let Some(ev) = event.as_event::<api::template::events::DeploymentRequested>()? {
        
        // 1. Get the raw string exactly as the blockchain stored it
        let raw_string = String::from_utf8(ev.image.clone())?;

        // 2. Be smart: Check if the user accidentally sent a literal hex string
        let parsed_image = if raw_string.starts_with("0x") {
            // Strip the "0x" and decode the remaining hex characters into bytes
            let decoded_bytes = hex::decode(&raw_string[2..])?;
            // Convert those true bytes back into a standard Rust String
            String::from_utf8(decoded_bytes)?
        } else {
            // It was already a normal string, just use it
            raw_string
        };

        return Ok(DeploymentRequest {
            image: parsed_image,
            cpu_cores: ev.cpu_cores as u32,
            ram_mb: ev.ram_mb as u32,
        });
    }

    Err("Not a deployment event".into())
}

async fn run_container(docker: &Docker, deploy: &DeploymentRequest) -> anyhow::Result<()> {
    
    // 1. Check if the image belongs to GitHub Container Registry
    let is_ghcr = deploy.image.starts_with("ghcr.io");
    
    // 2. Conditionally load credentials
    let credentials = if is_ghcr {
        let gh_user = env::var("GHCR_USERNAME").context("Missing GHCR_USERNAME in .env")?;
        let gh_pat = env::var("GHCR_PAT").context("Missing GHCR_PAT in .env")?;

        Some(bollard::auth::DockerCredentials {
            username: Some(gh_user),
            password: Some(gh_pat), 
            serveraddress: Some("ghcr.io".to_string()),
            ..Default::default()
        })
    } else {
        // For public images like "hello-world", send no credentials
        None
    };

    let image_opts = Some(CreateImageOptions {
        from_image: Some(deploy.image.clone()),
        ..Default::default()
    });
    
    // 3. Pass the dynamic credentials to Docker
    let mut stream = docker.create_image(image_opts, None, credentials);
    
    while let Some(result) = stream.next().await {
        match result {
            Ok(msg) => {
                if let Some(err) = msg.error_detail {
                    anyhow::bail!("Docker API refused the pull: {:?}", err);
                }
                println!("Pulling: {:?}", msg);
            }
            Err(e) => {
                anyhow::bail!("Failed to connect to Docker daemon: {}", e);
            }
        }
    }

    // ... (Your host_config and container startup logic stays the same)
    
    Ok(())
}

async fn ensure_isolated_network(docker: &Docker) -> anyhow::Result<()> {
    let network_name = "isolate_bridge";

    // 1. Check existing networks
    let list_options = Some(ListNetworksOptions {
        ..Default::default()
    });
    
    let networks = docker.list_networks(list_options).await?;
    
    let network_exists = networks.iter().any(|net| {
        net.name.as_deref() == Some(network_name)
    });

    // 2. Create it if it doesn't exist
    if !network_exists {
        println!("🔧 Network '{}' not found. Creating it now...", network_name);
        
        let create_options = NetworkCreateRequest {
            name: network_name.to_string(),
            driver: Some("bridge".to_string()),
            // Set 'internal' to true if you want to completely block external internet access 
            // from the container (highly recommended for untrusted code execution).
            internal: Some(true),
            ..Default::default()
        };

        docker.create_network(create_options).await?;
    } else {
        println!("✅ Network '{}' already exists.", network_name);
    }
    Ok(())
}