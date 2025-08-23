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
  }

  .page-header {
    text-align: center;
    margin-bottom: 2rem;
  }

  .page-header h1 {
    margin: 0 0 0.5rem 0;
    color: #333;
  }

  .page-header p {
    margin: 0;
    color: #666;
    font-size: 1.1rem;
  }

  .simulator-layout {
    display: grid;
    grid-template-columns: 300px 1fr 350px;
    gap: 1.5rem;
    align-items: start;
  }

  .control-panel,
  .result-panel {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .canvas-section {
    min-height: 600px;
  }

  .card h2 {
    margin: 0 0 1rem 0;
    color: #333;
    font-size: 1.2rem;
  }

  .error-message {
    background: #fee;
    color: #c33;
    padding: 0.75rem;
    border-radius: 4px;
    border: 1px solid #fcc;
    margin-top: 1rem;
  }

  .loading {
    text-align: center;
    padding: 2rem;
  }

  .spinner {
    width: 40px;
    height: 40px;
    border: 4px solid #f3f3f3;
    border-top: 4px solid #667eea;
    border-radius: 50%;
    animation: spin 1s linear infinite;
    margin: 0 auto 1rem auto;
  }

  @keyframes spin {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
  }

  .output-values h3 {
    margin: 0 0 1rem 0;
    color: #333;
    font-size: 1rem;
  }

  .signal-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    margin-bottom: 1rem;
  }

  .signal-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.5rem;
    background: #f8f9fa;
    border-radius: 4px;
  }

  .signal-name {
    font-weight: 600;
    color: #333;
  }

  .signal-value {
    font-family: 'Courier New', monospace;
    font-weight: bold;
    padding: 0.25rem 0.5rem;
    border-radius: 3px;
    min-width: 24px;
    text-align: center;
  }

  .signal-value.high {
    background: #d4edda;
    color: #155724;
    border: 1px solid #c3e6cb;
  }

  .signal-value.low {
    background: #f8d7da;
    color: #721c24;
    border: 1px solid #f5c6cb;
  }

  .delay-info {
    padding: 0.75rem;
    background: #e9ecef;
    border-radius: 4px;
    font-size: 0.9rem;
    color: #495057;
  }

  .placeholder {
    text-align: center;
    padding: 3rem 2rem;
    color: #999;
  }

  .placeholder-content h3 {
    margin: 0 0 0.5rem 0;
  }

  .placeholder-content p {
    margin: 0;
  }

  @media (max-width: 1200px) {
    .simulator-layout {
      grid-template-columns: 1fr;
      grid-template-rows: auto auto auto;
    }

    .control-panel,
    .result-panel {
      order: 1;
    }

    .canvas-section {
      order: 2;
    }
  }

  @media (max-width: 768px) {
    .simulator-layout {
      gap: 1rem;
    }

    .canvas-section {
      min-height: 400px;
    }
  }
</style>
