<script lang="ts">
  import { onMount } from 'svelte'
  import CircuitCanvas from '../components/circuit/CircuitCanvas.svelte'
  import CircuitControls from '../components/circuit/CircuitControls.svelte'
  import SimulationSteps from '../components/circuit/SimulationSteps.svelte'
  import type { Circuit, CircuitRequest, CircuitResponse, GateInfo } from '../types/circuit'

  let availableGates: GateInfo[] = []
  let currentCircuit: Circuit | null = null
  let simulationResult: CircuitResponse | null = null
  let isSimulating = false
  let error: string | null = null

  /**
   * 获取可用的逻辑门信息
   */
  async function loadAvailableGates() {
    try {
      const response = await fetch('/api/circuit/gates')
      if (!response.ok) {
        throw new Error(`获取逻辑门信息失败: ${response.statusText}`)
      }
      availableGates = await response.json()
    } catch (err) {
      console.error('加载逻辑门信息失败:', err)
      error = err instanceof Error ? err.message : '加载失败'
    }
  }

  /**
   * 执行电路模拟
   */
  async function simulateCircuit(circuit: Circuit, inputValues: Record<string, boolean>) {
    if (!circuit) return

    isSimulating = true
    error = null
    simulationResult = null

    try {
      const request: CircuitRequest = {
        circuit,
        input_values: inputValues,
      }

      const response = await fetch('/api/circuit/simulate', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(request),
      })

      if (!response.ok) {
        throw new Error(`模拟失败: ${response.statusText}`)
      }

      simulationResult = await response.json()
    } catch (err) {
      error = err instanceof Error ? err.message : '模拟过程中发生未知错误'
      console.error('模拟错误:', err)
    } finally {
      isSimulating = false
    }
  }

  /**
   * 处理电路变化
   */
  function handleCircuitChange(event: CustomEvent<Circuit>) {
    currentCircuit = event.detail
    simulationResult = null
    error = null
  }

  /**
   * 处理模拟请求
   */
  function handleSimulate(event: CustomEvent<{ circuit: Circuit; inputValues: Record<string, boolean> }>) {
    const { circuit, inputValues } = event.detail
    simulateCircuit(circuit, inputValues)
  }

  /**
   * 清除模拟结果
   */
  function clearSimulation() {
    simulationResult = null
    error = null
  }

  // 组件挂载时加载数据
  onMount(() => {
    loadAvailableGates()
  })
</script>

<div class="circuit-simulator">
  <div class="page-header">
    <h1>电路交互式模拟</h1>
    <p>构建逻辑电路，观察信号传播过程，理解数字电路工作原理</p>
  </div>

  <div class="simulator-layout">
    <!-- 左侧控制面板 -->
    <div class="control-panel">
      <div class="card">
        <h2>电路控制</h2>
        <CircuitControls
          {availableGates}
          {currentCircuit}
          {isSimulating}
          on:circuitChange={handleCircuitChange}
          on:simulate={handleSimulate}
          on:clear={clearSimulation}
        />
        
        {#if error}
          <div class="error-message">
            <strong>错误:</strong> {error}
          </div>
        {/if}
      </div>
    </div>

    <!-- 中间电路画布 -->
    <div class="canvas-section">
      <div class="card">
        <h2>电路设计</h2>
        <CircuitCanvas
          {availableGates}
          {currentCircuit}
          {simulationResult}
          on:circuitChange={handleCircuitChange}
        />
      </div>
    </div>

    <!-- 右侧模拟结果 -->
    <div class="result-panel">
      {#if isSimulating}
        <div class="card">
          <div class="loading">
            <div class="spinner"></div>
            <p>正在模拟中...</p>
          </div>
        </div>
      {:else if simulationResult}
        <div class="card">
          <h2>模拟结果</h2>
          <div class="output-values">
            <h3>输出信号:</h3>
            <div class="signal-list">
              {#each Object.entries(simulationResult.output_values) as [signalId, value]}
                <div class="signal-item">
                  <span class="signal-name">{signalId}:</span>
                  <span class="signal-value" class:high={value} class:low={!value}>
                    {value ? '1' : '0'}
                  </span>
                </div>
              {/each}
            </div>
            <div class="delay-info">
              <strong>总传播延迟:</strong> {simulationResult.total_delay} 步
            </div>
          </div>
        </div>

        <div class="card">
          <h2>传播过程</h2>
          <SimulationSteps steps={simulationResult.simulation_steps} />
        </div>
      {:else}
        <div class="card placeholder">
          <div class="placeholder-content">
            <h3>等待模拟</h3>
            <p>请设计电路并设置输入信号，然后点击模拟按钮</p>
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .circuit-simulator {
    max-width: 1400px;
    margin: 0 auto;
    position: relative;
  }

  .page-header {
    text-align: center;
    margin-bottom: var(--spacing-xl);
    padding: var(--spacing-xl);
    background: rgba(255, 255, 255, 0.8);
    backdrop-filter: blur(10px);
    border-radius: var(--radius-xl);
    border: 1px solid rgba(255, 255, 255, 0.2);
    box-shadow: var(--shadow-md);
  }

  .page-header h1 {
    margin: 0 0 var(--spacing-sm) 0;
    color: var(--neutral-800);
    font-size: 2.25rem;
    font-weight: 700;
    background: var(--gradient-primary);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .page-header p {
    margin: 0;
    color: var(--neutral-600);
    font-size: 1.125rem;
    font-weight: 400;
  }

  .simulator-layout {
    display: grid;
    grid-template-columns: 320px 1fr 380px;
    gap: var(--spacing-lg);
    align-items: start;
  }

  .control-panel,
  .result-panel {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-lg);
  }

  .control-panel {
    position: sticky;
    top: var(--spacing-xl);
  }

  .result-panel {
    position: sticky;
    top: var(--spacing-xl);
    max-height: calc(100vh - 160px);
    overflow-y: auto;
  }

  .canvas-section {
    min-height: 600px;
    position: relative;
  }

  .card h2 {
    margin: 0 0 var(--spacing-lg) 0;
    color: var(--neutral-800);
    font-size: 1.375rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
  }

  .card h2::before {
    content: '';
    width: 4px;
    height: 1.5rem;
    background: var(--gradient-primary);
    border-radius: var(--radius-sm);
  }

  /* 错误消息样式优化 */
  .error-message {
    background: var(--error-100);
    color: var(--error-500);
    padding: var(--spacing-md);
    border-radius: var(--radius-md);
    border-left: 4px solid var(--error-500);
    margin-top: var(--spacing-lg);
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
    animation: slideInDown 0.3s ease-out;
  }

  .error-message::before {
    content: '⚠️';
    font-size: 1.25rem;
  }

  @keyframes slideInDown {
    from {
      opacity: 0;
      transform: translateY(-10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  /* 加载状态样式优化 */
  .loading {
    text-align: center;
    padding: var(--spacing-2xl);
    color: var(--neutral-600);
  }

  .spinner {
    width: 48px;
    height: 48px;
    border: 4px solid var(--neutral-200);
    border-top: 4px solid var(--primary-600);
    border-radius: 50%;
    animation: spin 1s linear infinite;
    margin: 0 auto var(--spacing-lg) auto;
    position: relative;
  }

  .spinner::after {
    content: '';
    position: absolute;
    top: 50%;
    left: 50%;
    width: 24px;
    height: 24px;
    border: 2px solid var(--primary-300);
    border-top: 2px solid transparent;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    animation: spin 0.5s linear infinite reverse;
  }

  @keyframes spin {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
  }

  .loading p {
    font-size: 1.125rem;
    font-weight: 500;
    margin: 0;
  }

  /* 输出信号值样式优化 */
  .output-values {
    animation: fadeInUp 0.5s ease-out;
  }

  @keyframes fadeInUp {
    from {
      opacity: 0;
      transform: translateY(20px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .output-values h3 {
    margin: 0 0 var(--spacing-lg) 0;
    color: var(--neutral-800);
    font-size: 1.125rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
  }

  .output-values h3::before {
    content: '⚡';
    font-size: 1.25rem;
  }

  .signal-list {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-sm);
    margin-bottom: var(--spacing-lg);
  }

  .signal-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--spacing-md);
    background: rgba(255, 255, 255, 0.8);
    border-radius: var(--radius-md);
    border: 1px solid var(--neutral-200);
    transition: all var(--transition-medium);
    position: relative;
    overflow: hidden;
  }

  .signal-item::before {
    content: '';
    position: absolute;
    left: -100%;
    top: 0;
    bottom: 0;
    width: 100%;
    background: linear-gradient(90deg, transparent, rgba(34, 197, 94, 0.1), transparent);
    transition: left var(--transition-medium);
  }

  .signal-item:hover::before {
    left: 100%;
  }

  .signal-item:hover {
    transform: translateX(4px);
    box-shadow: var(--shadow-sm);
    border-color: var(--success-500);
  }

  .signal-name {
    font-weight: 600;
    color: var(--neutral-800);
    display: flex;
    align-items: center;
    gap: var(--spacing-xs);
  }

  .signal-name::before {
    content: '';
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--primary-400);
  }

  .signal-value {
    font-family: var(--font-mono);
    font-weight: bold;
    padding: var(--spacing-xs) var(--spacing-md);
    border-radius: var(--radius-md);
    min-width: 32px;
    text-align: center;
    font-size: 1rem;
    transition: all var(--transition-fast);
  }

  .signal-value.high {
    background: var(--success-100);
    color: var(--success-500);
    border: 2px solid var(--success-500);
    box-shadow: 0 0 8px rgba(34, 197, 94, 0.3);
  }

  .signal-value.low {
    background: var(--error-100);
    color: var(--error-500);
    border: 2px solid var(--error-500);
    box-shadow: 0 0 8px rgba(239, 68, 68, 0.3);
  }

  /* 延迟信息样式优化 */
  .delay-info {
    padding: var(--spacing-lg);
    background: linear-gradient(135deg, var(--neutral-100) 0%, var(--neutral-50) 100%);
    border-radius: var(--radius-md);
    font-size: 1rem;
    color: var(--neutral-700);
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
    border: 1px solid var(--neutral-200);
  }

  .delay-info::before {
    content: '⏱️';
    font-size: 1.25rem;
  }

  /* 占位符样式优化 */
  .placeholder {
    text-align: center;
    padding: var(--spacing-2xl);
    color: var(--neutral-500);
    background: linear-gradient(135deg, var(--neutral-50) 0%, var(--neutral-100) 100%);
    position: relative;
    overflow: hidden;
  }

  .placeholder::before {
    content: '';
    position: absolute;
    top: -50%;
    left: -50%;
    width: 200%;
    height: 200%;
    background: radial-gradient(circle, rgba(99, 102, 241, 0.03) 0%, transparent 70%);
    animation: rotate 20s linear infinite;
    pointer-events: none;
  }

  @keyframes rotate {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
  }

  .placeholder-content {
    position: relative;
    z-index: 1;
  }

  .placeholder-content h3 {
    margin: 0 0 var(--spacing-sm) 0;
    color: var(--neutral-600);
    font-size: 1.25rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--spacing-sm);
  }

  .placeholder-content h3::before {
    content: '🔌';
    font-size: 1.5rem;
  }

  .placeholder-content p {
    margin: 0;
    font-size: 1rem;
    line-height: 1.5;
  }

  /* 响应式设计优化 */
  @media (max-width: 1200px) {
    .simulator-layout {
      grid-template-columns: 1fr;
      grid-template-rows: auto auto auto;
      gap: var(--spacing-lg);
    }

    .control-panel,
    .result-panel {
      position: static;
      order: 1;
    }

    .canvas-section {
      order: 2;
      min-height: 500px;
    }

    .result-panel {
      max-height: none;
    }
  }

  @media (max-width: 768px) {
    .page-header {
      padding: var(--spacing-lg);
    }

    .page-header h1 {
      font-size: 1.875rem;
    }

    .page-header p {
      font-size: 1rem;
    }

    .simulator-layout {
      gap: var(--spacing-md);
    }

    .canvas-section {
      min-height: 400px;
    }

    .signal-item {
      padding: var(--spacing-sm);
    }

    .signal-value {
      min-width: 28px;
      font-size: 0.875rem;
      padding: var(--spacing-xs);
    }

    .delay-info {
      padding: var(--spacing-md);
      font-size: 0.875rem;
    }

    .placeholder {
      padding: var(--spacing-xl);
    }
  }
</style>
