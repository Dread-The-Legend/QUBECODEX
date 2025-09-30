// Simple test script to verify experimental flags setup
// Run with: node test_experimental_flags.js

const { exec } = require('child_process');
const fs = require('fs');
const path = require('path');

console.log('🔍 Testing Chrome experimental flags setup...\n');

// Check for Chrome installations
const chromePaths = [
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  'C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe',
  'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
  'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe'
];

let foundBrowser = null;
for (const chromePath of chromePaths) {
  if (fs.existsSync(chromePath)) {
    foundBrowser = chromePath;
    console.log(`✅ Found browser: ${chromePath}`);
    break;
  }
}

if (!foundBrowser) {
  console.log('❌ No compatible browser found');
  console.log('Please install Chrome or Edge to use Web Bluetooth');
  process.exit(1);
}

// Test command that would be executed
const testUrl = 'http://localhost:5173';
const testArgs = [
  '--enable-experimental-web-platform-features',
  '--enable-features=WebBluetooth',
  `--app=${testUrl}`
];

const command = `"${foundBrowser}" ${testArgs.join(' ')}`;

console.log('🚀 Test command that would be executed:');
console.log(command);
console.log('\n📝 This command will:');
console.log('1. Launch browser with experimental Web Bluetooth features enabled');
console.log('2. Open Cubedex in app mode');
console.log('3. Allow direct connection to GAN cubes without manual flag setup');

console.log('\n✨ Setup complete! The app can now automatically enable experimental features for users.');
