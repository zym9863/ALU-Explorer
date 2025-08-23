<script lang="ts">
  import { onMount, createEventDispatcher } from 'svelte'
  import type { Circuit, GateInfo, CircuitResponse, Gate, Position } from '../../types/circuit'

  export let availableGates: GateInfo[] = []
  export let currentCircuit: Circuit | null = null
  export let simulationResult: CircuitResponse | null = null

  const dispatch = createEventDispatcher<{
    circuitChange: Circuit
  }>()

  let canvas: HTMLCanvasElement
  let ctx: CanvasRenderingContext2D
  let canvasWidth = 800
  let canvasHeight = 600

  // 绘制参数
  const GATE_WIDTH = 60
  const GATE_HEIGHT = 40
  const SIGNAL_RADIUS = 8
  const GRID_SIZE = 20

  /**
   * 初始化画布
   */
  function initCanvas() {
    if (!canvas) return
    
    ctx = canvas.getContext('2d')!
    canvas.width = canvasWidth
    canvas.height = canvasHeight
    
    drawCircuit()
  }

  /**
   * 绘制电路
   */
  function drawCircuit() {
    if (!ctx || !currentCircuit) return

    // 清空画布
    ctx.clearRect(0, 0, canvasWidth, canvasHeight)
    
    // 绘制网格
    drawGrid()
    
    // 绘制连接线
    drawConnections()
    
    // 绘制逻辑门
    drawGates()
    
    // 绘制输入输出信号
    drawSignals()
  }

  /**
   * 绘制网格
   */
  function drawGrid() {
    ctx.strokeStyle = '#f0f0f0'
    ctx.lineWidth = 1

    // 垂直线
    for (let x = 0; x <= canvasWidth; x += GRID_SIZE) {
      ctx.beginPath()
      ctx.moveTo(x, 0)
      ctx.lineTo(x, canvasHeight)
      ctx.stroke()
    }

    // 水平线
    for (let y = 0; y <= canvasHeight; y += GRID_SIZE) {
      ctx.beginPath()
      ctx.moveTo(0, y)
      ctx.lineTo(canvasWidth, y)
      ctx.stroke()
    }
  }

  /**
   * 绘制逻辑门
   */
  function drawGates() {
    if (!currentCircuit) return

    currentCircuit.gates.forEach(gate => {
      drawGate(gate)
    })
  }

  /**
   * 绘制单个逻辑门
   */
  function drawGate(gate: Gate) {
    const { x, y } = gate.position
    const gateInfo = availableGates.find(g => g.gate_type === gate.gate_type)
    
    // 绘制门体
    ctx.fillStyle = '#ffffff'
    ctx.strokeStyle = '#333333'
    ctx.lineWidth = 2
    
    ctx.fillRect(x - GATE_WIDTH/2, y - GATE_HEIGHT/2, GATE_WIDTH, GATE_HEIGHT)
    ctx.strokeRect(x - GATE_WIDTH/2, y - GATE_HEIGHT/2, GATE_WIDTH, GATE_HEIGHT)
    
    // 绘制门符号
    ctx.fillStyle = '#333333'
    ctx.font = '16px Arial'
    ctx.textAlign = 'center'
    ctx.textBaseline = 'middle'
    ctx.fillText(gateInfo?.symbol || gate.gate_type, x, y)
    
    // 绘制门ID
    ctx.font = '12px Arial'
    ctx.fillText(gate.id, x, y + GATE_HEIGHT/2 + 15)
    
    // 绘制输入端口
    gate.inputs.forEach((inputId, index) => {
      const inputY = y - (gate.inputs.length - 1) * 10 / 2 + index * 10
      ctx.fillStyle = '#666666'
      ctx.beginPath()
      ctx.arc(x - GATE_WIDTH/2 - 5, inputY, 3, 0, 2 * Math.PI)
      ctx.fill()
      
      // 输入标签
      ctx.font = '10px Arial'
      ctx.textAlign = 'right'
      ctx.fillText(inputId, x - GATE_WIDTH/2 - 10, inputY)
    })
    
    // 绘制输出端口
    ctx.fillStyle = '#666666'
    ctx.beginPath()
    ctx.arc(x + GATE_WIDTH/2 + 5, y, 3, 0, 2 * Math.PI)
    ctx.fill()
    
    // 输出标签
    ctx.font = '10px Arial'
    ctx.textAlign = 'left'
    ctx.fillText(gate.output, x + GATE_WIDTH/2 + 10, y)
  }

  /**
   * 绘制连接线
   */
  function drawConnections() {
    if (!currentCircuit) return

    ctx.strokeStyle = '#333333'
    ctx.lineWidth = 2

    currentCircuit.connections.forEach(connection => {
      // 这里简化处理，实际应该根据信号位置绘制连接线
      // 由于当前的电路模型比较简单，暂时跳过连接线的绘制
    })
  }

  /**
   * 绘制输入输出信号
   */
  function drawSignals() {
    if (!currentCircuit) return

    // 绘制输入信号
    currentCircuit.inputs.forEach((inputId, index) => {
      const x = 50
      const y = 100 + index * 60
      
      drawSignalNode(x, y, inputId, getSignalValue(inputId))
    })

    // 绘制输出信号
    currentCircuit.outputs.forEach((outputId, index) => {
      const x = canvasWidth - 50
      const y = 100 + index * 60
      
      drawSignalNode(x, y, outputId, getSignalValue(outputId))
    })
  }

  /**
   * 绘制信号节点
   */
  function drawSignalNode(x: number, y: number, signalId: string, value: boolean | null) {
    // 绘制信号圆圈
    ctx.fillStyle = value === true ? '#28a745' : value === false ? '#dc3545' : '#6c757d'
    ctx.strokeStyle = '#333333'
    ctx.lineWidth = 2
    
    ctx.beginPath()
    ctx.arc(x, y, SIGNAL_RADIUS, 0, 2 * Math.PI)
    ctx.fill()
    ctx.stroke()
    
    // 绘制信号值
    ctx.fillStyle = '#ffffff'
    ctx.font = '12px Arial'
    ctx.textAlign = 'center'
    ctx.textBaseline = 'middle'
    ctx.fillText(value === null ? '?' : value ? '1' : '0', x, y)
    
    // 绘制信号标签
    ctx.fillStyle = '#333333'
    ctx.font = '14px Arial'
    ctx.fillText(signalId, x, y + SIGNAL_RADIUS + 20)
  }

  /**
   * 获取信号值
   */
  function getSignalValue(signalId: string): boolean | null {
    if (simulationResult?.output_values[signalId] !== undefined) {
      return simulationResult.output_values[signalId]
    }
    return null
  }

  /**
   * 处理画布点击事件
   */
  function handleCanvasClick(event: MouseEvent) {
    const rect = canvas.getBoundingClientRect()
    const x = event.clientX - rect.left
    const y = event.clientY - rect.top
    
    // 这里可以添加交互逻辑，比如选择门、移动门等
    console.log('Canvas clicked at:', x, y)
  }

  // 响应式重绘
  $: if (currentCircuit || simulationResult) {
    if (ctx) {
      drawCircuit()
    }
  }

  onMount(() => {
    initCanvas()
  })
</script>

<div class="circuit-canvas-container">
  <canvas
    bind:this={canvas}
    width={canvasWidth}
    height={canvasHeight}
    on:click={handleCanvasClick}
    class="circuit-canvas"
  ></canvas>
  
  <div class="canvas-info">
    <div class="info-item">
      <strong>电路名称:</strong> {currentCircuit?.name || '未选择'}
    </div>
    <div class="info-item">
      <strong>逻辑门数量:</strong> {currentCircuit?.gates.length || 0}
    </div>
    <div class="info-item">
      <strong>输入信号:</strong> {currentCircuit?.inputs.length || 0}
    </div>
    <div class="info-item">
      <strong>输出信号:</strong> {currentCircuit?.outputs.length || 0}
    </div>
  </div>
</div>

<style>
  .circuit-canvas-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .circuit-canvas {
    border: 2px solid #ddd;
    border-radius: 8px;
    background: white;
    cursor: crosshair;
    max-width: 100%;
    height: auto;
  }

  .circuit-canvas:hover {
    border-color: #667eea;
  }

  .canvas-info {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 0.5rem;
    padding: 1rem;
    background: #f8f9fa;
    border-radius: 6px;
  }

  .info-item {
    font-size: 0.9rem;
    color: #666;
  }

  .info-item strong {
    color: #333;
  }

  @media (max-width: 768px) {
    .circuit-canvas {
      width: 100%;
      max-width: 100%;
    }

    .canvas-info {
      grid-template-columns: 1fr;
    }
  }
</style>
