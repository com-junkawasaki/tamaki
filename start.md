# Tamaki Actor VM 起動・検証手順

## 📋 概要
このドキュメントでは、Autopoietic Actor VMの起動と検証に必要な手順を記述します。
システムはMerkle DAGに基づくプロセスネットワークトポロジーで構築されており、以下の順序で起動されます：

1. **VirtualHardwareTile** (GNN Service) - 計算基盤
2. **PhiOracle** (Teacher Service) - Φスコア監視・計算
3. **TaskScheduler** (API Gateway) - タスクスケジューリング・監視

## 🚀 環境セットアップ

### 1. 前提条件の確認
```bash
# Dockerの動作確認
docker --version
docker-compose --version

# Minikubeの動作確認
minikube version

# Tiltの動作確認
tilt version

# Rust環境の確認
cargo --version
rustc --version
```

### 1.5. Docker Desktopのディスク容量設定
**重要**: Docker Desktopのディスク容量が不足している場合は、以下の手順で容量を増やしてください：

1. Docker Desktopアプリケーションを開く
2. 設定（Settings）→ Resources → Advanced
3. Disk image sizeを64GB以上に設定
4. Apply & Restartをクリックして再起動

または、以下のコマンドでキャッシュをクリア：
```bash
# Dockerキャッシュのクリア
docker system prune -a -f
docker volume prune -f
docker builder prune -a
```

### 2. 依存関係のインストール
```bash
# 必要なツールのインストール
# macOSの場合:
brew install docker minikube tilt protobuf

# またはUbuntu/Debianの場合:
# sudo apt-get update
# sudo apt-get install docker.io minikube tilt protobuf-compiler
```

## 🏗️ 開発環境の構築

### 3. 開発環境の選択

#### オプション1: Tilt + Kubernetes (推奨)
```bash
# Minikubeクラスターの起動
minikube start

# クラスターの状態確認
minikube status

# kubectlのコンテキスト設定
kubectl config use-context minikube
```

#### オプション2: Podman Compose (Docker代替)
```bash
# Podmanのインストール確認
podman --version

# Podman Composeのインストール確認
podman-compose --version

# 環境変数の設定
export OPENROUTER_API_KEY=your_api_key_here
```

### 4. 環境別の起動方法

#### Tilt + Kubernetes での起動
```bash
# プロジェクトディレクトリに移動
cd /path/to/tamaki

# Tiltの起動（バックグラウンドで実行）
tilt up
```

#### Podman Compose での起動
```bash
# プロジェクトディレクトリに移動
cd /path/to/tamaki

# 環境変数の設定（.envファイルから読み込み）
export $(grep -v '^#' .env | xargs)

# Podman Composeで起動
podman-compose up --build

# またはデタッチドモードで起動
podman-compose up --build -d

# ログの確認
podman-compose logs -f

# サービスの停止
podman-compose down
```

**便利スクリプト:**
```bash
# 自動セットアップと起動
./scripts/start-podman.sh

# サービスの停止
./scripts/stop-podman.sh
```

**Makefileターゲット:**
```bash
# Podman Composeを使った起動
make podman-up

# サービスの停止
make podman-down

# ログの確認
make podman-logs

# ステータスの確認
make podman-status
```

**Podman Compose固有の設定:**
- `docker-compose.podman.yml`: Podman固有のオーバーライド設定
- `.env`: 環境変数設定（OPENROUTER_API_KEY必須）
- ネットワーク: `actor-net`（Podman bridgeネットワーク）

**起動が成功すると以下のサービスが利用可能になります：**
- **GNN Service** (VirtualHardwareTile): http://localhost:8080
- **Teacher Service** (PhiOracle): http://localhost:8081
- **API Gateway** (TaskScheduler): http://localhost:3000

### 5. サービス起動確認
```bash
# Kubernetesポッドの状態確認
kubectl get pods

# すべてのポッドがRunning状態になるまで待つ
kubectl get pods --watch

# サービスが正常に起動していることを確認
curl http://localhost:8080/health  # GNN Service
curl http://localhost:8081/health  # Teacher Service
curl http://localhost:3000/health   # API Gateway
```

## 🎯 Actor VMの検証

### 6. アクターシステムの初期化
```bash
# API Gateway経由でアクターの状態を確認
curl http://localhost:3000/api/actors

# レスポンス例:
# []
# (まだアクターが存在しない状態)
```

### 7. アクターの生成と実行
```bash
# シミュレーションの開始（10個のアクター、3600秒間）
curl -X POST http://localhost:3000/start-simulation \
  -H "Content-Type: application/json" \
  -d '{"num_actors": 10, "duration_secs": 3600}'

# またはコマンドラインから直接実行
./target/release/vm-cli start-simulation 10 3600
```

### 8. アクターの成長観測
```bash
# アクターの状態をリアルタイムで監視
while true; do
  curl http://localhost:3000/api/actors
  sleep 5
done

# 各アクターの情報:
# - actor_id: アクターのユニークID
# - pih_nodes: ProgramInteractionHypergraphのノード数
# - well_becoming_score: Φスコア（Well-becoming指標）
# - dna_length: アクターのDNA長
# - message_count: 処理したメッセージ数
```

### 9. システム全体の健全性確認
```bash
# GNNサービスの稼働確認
curl http://localhost:8080/status

# Teacherサービスの稼働確認
curl http://localhost:8081/status

# アクター間の通信確認（Gossipメッセージ）
# ログでGossipメッセージのやり取りを確認
tilt logs | grep "Gossip"
```

## 🔍 監視・デバッグ

### 10. Tilt UIでの監視
1. ブラウザで http://localhost:10350 を開く
2. 各サービスのログを確認
3. ポッドの状態をリアルタイムで監視
4. エラーが発生した場合はログから原因を特定

### 11. ログの確認
```bash
# Tilt全体のログ確認
tilt logs

# 特定サービスのログ確認
kubectl logs -f deployment/gnn-service-deployment
kubectl logs -f deployment/teacher-service-deployment
kubectl logs -f deployment/vm-cli-deployment
```

### 12. メトリクスの確認
```bash
# アクターのΦスコアの推移を確認
curl http://localhost:3000/api/actors | jq '.[] | .well_becoming_score'

# システム全体の平均Φスコアを計算
curl http://localhost:3000/api/actors | jq '[.[] | .well_becoming_score] | add / length'
```

## 🛑 システムの停止

### 13. 正常終了
```bash
# シミュレーションの停止
# (API経由またはCtrl+Cで停止)

# Tiltの停止
tilt down

# Minikubeの停止
minikube stop
```

### 14. 緊急停止
```bash
# すべてのリソースを強制的に削除
kubectl delete all --all --all-namespaces

# Tiltの強制停止
tilt down --delete-namespaces

# Minikubeの完全停止
minikube delete
```

## 📊 期待される動作

### 正常動作時の指標
- **アクター数**: 10個以上
- **Φスコア**: 0.1以上（Well-becomingの指標）
- **PIHノード数**: 各アクターで100以上
- **メッセージ交換**: アクター間でGossipメッセージのやり取り
- **学習サイクル**: GNNによる継続的な学習と進化

### 異常時の対応
1. ポッドがCrashLoopBackOff状態の場合
   - ログを確認: `kubectl logs <pod-name>`
   - リソース不足の場合: `minikube start --memory 4096 --cpus 2`

2. サービスが応答しない場合
   - ネットワーク確認: `kubectl get services`
   - ポートフォワード再設定: `kubectl port-forward svc/api-gateway 3000:3000`

3. Φスコアが上昇しない場合
   - Teacher Serviceの設定確認
   - GNN Serviceの学習状態確認
   - アクター間の通信ログ確認

## 🔧 トラブルシューティング

### 一般的な問題
1. **Dockerイメージのビルドエラー**
   - Docker Desktopのディスク容量を増やす（64GB以上）
   - イメージのクリーンアップ: `docker system prune -a -f`
   - ビルドキャッシュのクリア: `docker builder prune -a`
   - Docker Desktopの再起動

2. **ディスク容量不足エラー**
   - Docker Desktop設定でDisk image sizeを増やす
   - 未使用イメージの削除: `docker image prune -a`
   - 未使用コンテナの削除: `docker container prune`
   - ビルドキャッシュの削除: `docker builder prune -a`

3. **Minikubeの起動エラー**
   - VT-x/AMD-vの有効化（BIOS設定）
   - Hyper-Vの無効化（Windowsの場合）
   - Docker Desktopの再起動

4. **Tiltの設定エラー**
   - キャッシュのクリア: `rm -rf .tilt`
   - Tiltfileの文法確認
   - Docker Desktopの再起動

### パフォーマンスチューニング
```bash
# Minikubeのリソース増強
minikube start --memory 8192 --cpus 4 --disk-size 50g

# Dockerのビルド最適化
export DOCKER_BUILDKIT=1
export COMPOSE_DOCKER_CLI_BUILD=1
```

---

## ✨ 次のステップ
1. アクターの長期学習観測（数時間〜数日）
2. マルチアクター協調学習の実装
3. UI管理画面でのリアルタイム監視
4. 外部システムとの連携

この手順に従えば、Autopoietic Actor VMが正常に起動し、Well-becoming（Φスコア）の継続的な向上が観測されるはずです。
