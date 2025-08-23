<script lang="ts">
  import { createEventDispatcher } from 'svelte'
  import { Plus, Play, Trash2 } from 'lucide-svelte'
  import type { Circuit, GateInfo } from '../../types/circuit'

  export let availableGates: GateInfo[] = []
  export let currentCircuit: Circuit | null = null
  export let isSimulating = false

  const dispatch = createEventDispatcher<{
    circuitChange: Circuit
    simulate: { circuit: Circuit; inputValues: Record<string, boolean> }
    clear: void
  }>()

  // 预定义电路模板
  const circuitTemplates = [
    { name: '半加器', id: 'half_adder' },
    { name: '全加器', id: 'full_adder' },
    { name: '2位比较器', id: '2bit_comparator' },
  ]

  let selectedTemplate = 'half_adder'
  let inputValues: Record<string, boolean> = {}

  /**
   * 创建预定义电路
   */
  function createPredefinedCircuit(templateId: string): Circuit {
    switch (templateId) {
      case 'half_adder':
        return {
          name: '半加器',
          gates: [
            {
              id: 'xor1',
              gate_type: 'Xor',
              inputs: ['A', 'B'],
              output: 'Sum',
              position: { x: 200, y: 100 },
            },
            {
              id: 'and1',
              gate_type: 'And',
              inputs: ['A', 'B'],
              output: 'Carry',
              position: { x: 200, y: 200 },
            },
          ],
          connections: [],
          inputs: ['A', 'B'],
          outputs: ['Sum', 'Carry'],
        }

      case 'full_adder':
        return {
          name: '全加器',
          gates: [
            {
              id: 'xor1',
              gate_type: 'Xor',
              inputs: ['A', 'B'],
              output: 'temp1',
              position: { x: 150, y: 100 },
            },
            {
              id: 'xor2',
              gate_type: 'Xor',
              inputs: ['temp1', 'Cin'],
              output: 'Sum',
              position: { x: 300, y: 100 },
            },
            {
              id: 'and1',
              gate_type: 'And',
              inputs: ['A', 'B'],
              output: 'temp2',
              position: { x: 150, y: 200 },
            },
            {
              id: 'and2',
              gate_type: 'And',
              inputs: ['temp1', 'Cin'],
              output: 'temp3',
              position: { x: 300, y: 200 },
            },
            {
              id: 'or1',
              gate_type: 'Or',
              inputs: ['temp2', 'temp3'],
              output: 'Cout',
              position: { x: 450, y: 200 },
            },
          ],
          connections: [],
          inputs: ['A', 'B', 'Cin'],
          outputs: ['Sum', 'Cout'],
        }

      case '2bit_comparator':
        return {
          name: '2位比较器',
          gates: [
            {
              id: 'xnor1',
              gate_type: 'Xnor',
              inputs: ['A1', 'B1'],
              output: 'eq1',
              position: { x: 150, y: 100 },
            },
            {
              id: 'xnor2',
              gate_type: 'Xnor',
              inputs: ['A0', 'B0'],
              output: 'eq0',
              position: { x: 150, y: 200 },
            },
            {
              id: 'and1',
              gate_type: 'And',
              inputs: ['eq1', 'eq0'],
              output: 'Equal',
              position: { x: 300, y: 150 },
            },
          ],
          connections: [],
          inputs: ['A1', 'A0', 'B1', 'B0'],
          outputs: ['Equal'],
        }

      default:
        return {
          name: '半加器',
          gates: [
            {
              id: 'xor1',
              gate_type: 'Xor',
              inputs: ['A', 'B'],
              output: 'Sum',
              position: { x: 200, y: 100 },
            },
            {
              id: 'and1',
              gate_type: 'And',
              inputs: ['A', 'B'],
              output: 'Carry',
              position: { x: 200, y: 200 },
            },
          ],
          connections: [],
          inputs: ['A', 'B'],
          outputs: ['Sum', 'Carry'],
        }
    }
  }

  /**
   * 处理电路模板选择
   */
  function handleTemplateChange() {
    const circuit = createPredefinedCircuit(selectedTemplate)
    currentCircuit = circuit
    
    // 初始化输入值
    inputValues = {}
    circuit.inputs.forEach(inputId => {
      inputValues[inputId] = false
    })
    
    dispatch('circuitChange', circuit)
  }

  /**
   * 处理模拟请求
   */
  function handleSimulate() {
    if (!currentCircuit) return
    
    dispatch('simulate', {
      circuit: currentCircuit,
      inputValues: { ...inputValues }
    })
  }

  /**
   * 清除电路
   */
  function handleClear() {
    currentCircuit = null
    inputValues = {}
    dispatch('clear')
  }

  // 初始化默认电路
  if (!currentCircuit) {
    handleTemplateChange()
  }
</script>

<div class="circuit-controls">
  <!-- 电路模板选择 -->
  <div class="control-section">
    <h3>电路模板</h3>
    <div class="form-group">
      <label for="template-select">选择模板:</label>
      <select 
        id="template-select" 
        bind:value={selectedTemplate} 
        on:change={handleTemplateChange}
        class="select"
        disabled={isSimulating}
      >
        {#each circuitTemplates as template}
          <option value={template.id}>{template.name}</option>
        {/each}
      </select>
    </div>
  </div>

  <!-- 输入信号设置 -->
  {#if currentCircuit && currentCircuit.inputs.length > 0}
    <div class="control-section">
      <h3>输入信号</h3>
      <div class="input-signals">
        {#each currentCircuit.inputs as inputId}
          <div class="signal-control">
            <label class="signal-label">
              <input
                type="checkbox"
                bind:checked={inputValues[inputId]}
                disabled={isSimulating}
              />
              <span class="signal-name">{inputId}</span>
              <span class="signal-value" class:high={inputValues[inputId]} class:low={!inputValues[inputId]}>
                {inputValues[inputId] ? '1' : '0'}
              </span>
            </label>
          </div>
        {/each}
      </div>
    </div>
  {/if}

  <!-- 可用逻辑门 -->
  <div class="control-section">
    <h3>可用逻辑门</h3>
    <div class="gates-list">
      {#each availableGates as gate}
        <div class="gate-item">
          <div class="gate-symbol">{gate.symbol}</div>
          <div class="gate-info">
            <div class="gate-name">{gate.name}</div>
            <div class="gate-description">{gate.description}</div>
          </div>
        </div>
      {/each}
    </div>
  </div>

  <!-- 操作按钮 -->
  <div class="control-section">
    <div class="action-buttons">
      <button
        class="btn btn-primary"
        on:click={handleSimulate}
        disabled={isSimulating || !currentCircuit}
      >
        <Play size={16} />
        {isSimulating ? '模拟中...' : '开始模拟'}
      </button>
      
      <button
        class="btn btn-secondary"
        on:click={handleClear}
        disabled={isSimulating}
      >
        <Trash2 size={16} />
        清除
      </button>
    </div>
  </div>
</div>

<style>
  .circuit-controls {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  .control-section {
    border-bottom: 1px solid #e9ecef;
    padding-bottom: 1rem;
  }

  .control-section:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }

  .control-section h3 {
    margin: 0 0 1rem 0;
    color: #333;
    font-size: 1rem;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .form-group label {
    font-weight: 600;
    color: #666;
    font-size: 0.9rem;
  }

  .input-signals {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .signal-control {
    background: #f8f9fa;
    border-radius: 4px;
    padding: 0.5rem;
  }

  .signal-label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
    font-weight: normal;
  }

  .signal-name {
    flex: 1;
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
    font-size: 0.8rem;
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

  .gates-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .gate-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem;
    background: #f8f9fa;
    border-radius: 4px;
    border: 1px solid #e9ecef;
  }

  .gate-symbol {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    background: white;
    border: 1px solid #ddd;
    border-radius: 4px;
    font-weight: bold;
    font-size: 1.2rem;
    color: #667eea;
  }

  .gate-info {
    flex: 1;
  }

  .gate-name {
    font-weight: 600;
    color: #333;
    font-size: 0.9rem;
  }

  .gate-description {
    color: #666;
    font-size: 0.8rem;
    line-height: 1.3;
  }

  .action-buttons {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    padding: 0.75rem;
    font-size: 0.9rem;
  }

  .btn-primary {
    background: #667eea;
  }

  .btn-primary:hover:not(:disabled) {
    background: #5a6fd8;
  }

  .btn-secondary {
    background: #6c757d;
  }

  .btn-secondary:hover:not(:disabled) {
    background: #5a6268;
  }
</style>
