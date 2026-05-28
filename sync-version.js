import fs from 'fs';
import path from 'path';

// 1. 读取根目录 package.json 的版本号
const pkgPath = path.resolve('package.json');
const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'));
const newVersion = pkg.version;

console.log(`检测到 package.json 版本号为: ${newVersion}`);

// 2. 更新 src-tauri/tauri.conf.json
const tauriConfigPath = path.resolve('src-tauri/tauri.conf.json');
if (fs.existsSync(tauriConfigPath)) {
    const tauriConfig = JSON.parse(fs.readFileSync(tauriConfigPath, 'utf8'));
    tauriConfig.version = newVersion;
    fs.writeFileSync(tauriConfigPath, JSON.stringify(tauriConfig, null, 2) + '\n');
    console.log('✓ 已同步至 tauri.conf.json');
}

// 3. 更新 src-tauri/Cargo.toml (使用正则替换)
const cargoPath = path.resolve('src-tauri/Cargo.toml');
if (fs.existsSync(cargoPath)) {
    let cargo = fs.readFileSync(cargoPath, 'utf8');
    // 匹配 [package] 下的第一行 version = "x.x.x"
    cargo = cargo.replace(/version = "[^"]+"/, `version = "${newVersion}"`);
    fs.writeFileSync(cargoPath, cargo);
    console.log('✓ 已同步至 Cargo.toml');
}

console.log('\n✨ 所有版本号已同步完成！');
