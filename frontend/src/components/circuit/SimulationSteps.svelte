<script lang="ts">
  import { onMount } from 'svelte'
  import { ChevronRight, Play, Pause, RotateCcw } from 'lucide-svelte'
  import type { SimulationStep } from '../../types/circuit'

  export let steps: SimulationStep[] = []

  let currentStep = 0
  let isPlaying = false
  let animationSpeed = 1000 // 毫秒
  let animationTimer: number | null = null

  /**
   * 开始自动播放动画
   */
  function startAnimation() {
    if (isPlaying || currentStep >= steps.length - 1) return
    
    isPlaying = true
    animationTimer = setInterval(() => {
      if (currentStep < steps.length - 1) {
        currentStep++
      } else {
        stopAnimation()
      }
    }, animationSpeed)
  }

  /**
   * 停止动画播放
   */
  function stopAnimation() {
    isPlaying = false
    if (animationTimer) {
      clearInterval(animationTimer)
      animationTimer = null
    }
  }

  /**
   * 重置到第一步
   */
  function resetAnimation() {
    stopAnimation()
    currentStep = 0
  }

  /**
   * 跳转到指定步骤
   */
  function goToStep(stepIndex: number) {
    stopAnimation()
    currentStep = Math.max(0, Math.min(stepIndex, steps.length - 1))
  }

  /**
   * 上一步
   */
  function previousStep() {
    if (currentStep > 0) {
      goToStep(currentStep - 1)
    }
  }

  /**
   * 下一步
   */
  function nextStep() {
    if (currentStep < steps.length - 1) {
      goToStep(currentStep + 1)
    }
  }

  // 清理定时器
  onMount(() => {
    return () => {
      if (animationTimer) {
        clearInterval(animationTimer)
      }
    }
  })

  // 当步骤改变时重置动画
  $: if (steps.length > 0) {
    resetAnimation()
  }
</script>

{#if steps.length > 0}
  <div class="simulation-steps">
    <!-- 控制面板 -->
    <div class="controls">
      <div class="playback-controls">
        <button 
          class="control-btn"
          on:click={resetAnimation}
          title="重置"
        >
          <RotateCcw size={14} />
        </button>
        
        <button 
          class="control-btn"
          on:click={previousStep}
          disabled={currentStep === 0}
          title="上一步"
        >
          <ChevronRight size={14} style="transform: rotate(180deg)" />
        </button>
        
        <button 
          class="control-btn primary"
          on:click={isPlaying ? stopAnimation : startAnimation}
          disabled={currentStep >= steps.length - 1 && !isPlaying}
          title={isPlaying ? "暂停" : "播放"}
        >
          {#if isPlaying}
            <Pause size={14} />
          {:else}
            <Play size={14} />
          {/if}
        </button>
        
        <button 
          class="control-btn"
          on:click={nextStep}
          disabled={currentStep >= steps.length - 1}
          title="下一步"
        >
          <ChevronRight size={14} />
        </button>
      </div>

      <div class="speed-control">
        <label for="speed">速度:</label>
        <select id="speed" bind:value={animationSpeed} class="select">
          <option value={2000}>慢</option>
          <option value={1000}>正常</option>
          <option value={500}>快</option>
        </select>
      </div>
    </div>

    <!-- 步骤进度条 -->
    <div class="progress-bar">
      <div class="progress-track">
        <div 
          class="progress-fill"
          style="width: {((currentStep + 1) / steps.length) * 100}%"
        ></div>
      </div>
      <div class="progress-text">
        步骤 {currentStep + 1} / {steps.length}
      </div>
    </div>

    <!-- 当前步骤显示 -->
    <div class="current-step">
      <div class="step-header">
        <h4>步骤 {steps[currentStep].step_number}: {steps[currentStep].description}</h4>
      </div>
      
      <div class="step-content">
        {#if steps[currentStep].signal_states.length > 0}
          <div class="signal-changes">
            <h5>信号变化:</h5>
            <div class="signals-grid">
              {#each steps[currentStep].signal_states as signal}
                <div class="signal-item">
                  <span class="signal-name">{signal.signal_id}:</span>
                  <span class="signal-value" class:high={signal.value} class:low={!signal.value}>
                    {signal.value ? '1' : '0'}
                  </span>
                  <span class="signal-time">t={signal.timestamp}</span>
                </div>
              {/each}
            </div>
          </div>
        {/if}
        
        {#if steps[currentStep].active_gates.length > 0}
          <div class="active-gates">
            <h5>活跃逻辑门:</h5>
            <div class="gates-list">
              {#each steps[currentStep].active_gates as gateId}
                <span class="gate-tag">{gateId}</span>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>

    <!-- 所有步骤概览 -->
    <div class="steps-overview">
      <h5>传播时序:</h5>
      <div class="steps-timeline">
        {#each steps as step, index}
          <button
            class="step-item"
            class:active={index === currentStep}
            class:completed={index < currentStep}
            on:click={() => goToStep(index)}
          >
            <div class="step-number">{step.step_number}</div>
            <div class="step-info">
              <div class="step-description">{step.description}</div>
              {#if step.signal_states.length > 0}
                <div class="step-signals">
                  {step.signal_states.length} 个信号变化
                </div>
              {/if}
            </div>
          </button>
        {/each}
      </div>
    </div>
  </div>
{:else}
  <div class="no-steps">
    <p>暂无模拟步骤</p>
  </div>
{/if}

<style>
  .simulation-steps {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .controls {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.75rem;
    background: #f8f9fa;
    border-radius: 4px;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .playback-controls {
    display: flex;
    gap: 0.25rem;
  }

  .control-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border: 1px solid #ddd;
    background: white;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .control-btn:hover:not(:disabled) {
    background: #f0f0f0;
    border-color: #bbb;
  }

  .control-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .control-btn.primary {
    background: #667eea;
    color: white;
    border-color: #667eea;
  }

  .control-btn.primary:hover:not(:disabled) {
    background: #5a6fd8;
  }

  .speed-control {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .speed-control label {
    font-size: 0.8rem;
    color: #666;
  }

  .speed-control .select {
    min-width: 80px;
    font-size: 0.8rem;
    padding: 0.25rem;
  }

  .progress-bar {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .progress-track {
    height: 6px;
    background: #e9ecef;
    border-radius: 3px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: linear-gradient(90deg, #667eea, #764ba2);
    transition: width 0.3s ease;
  }

  .progress-text {
    text-align: center;
    font-size: 0.8rem;
    color: #666;
  }

  .current-step {
    background: white;
    border: 1px solid #667eea;
    border-radius: 6px;
    overflow: hidden;
  }

  .step-header {
    background: #667eea;
    color: white;
    padding: 0.75rem;
  }

  .step-header h4 {
    margin: 0;
    font-size: 0.9rem;
  }

  .step-content {
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .signal-changes h5,
  .active-gates h5,
  .steps-overview h5 {
    margin: 0 0 0.5rem 0;
    color: #333;
    font-size: 0.9rem;
  }

  .signals-grid {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .signal-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.25rem 0.5rem;
    background: #f8f9fa;
    border-radius: 3px;
    font-size: 0.8rem;
  }

  .signal-name {
    font-weight: 600;
    color: #333;
    min-width: 60px;
  }

  .signal-value {
    font-family: 'Courier New', monospace;
    font-weight: bold;
    padding: 0.125rem 0.25rem;
    border-radius: 2px;
    min-width: 20px;
    text-align: center;
    font-size: 0.7rem;
  }

  .signal-value.high {
    background: #d4edda;
    color: #155724;
  }

  .signal-value.low {
    background: #f8d7da;
    color: #721c24;
  }

  .signal-time {
    color: #666;
    font-size: 0.7rem;
  }

  .gates-list {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }

  .gate-tag {
    background: #e9ecef;
    color: #495057;
    padding: 0.125rem 0.5rem;
    border-radius: 3px;
    font-size: 0.8rem;
    font-weight: 500;
  }

  .steps-timeline {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    max-height: 200px;
    overflow-y: auto;
  }

  .step-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem;
    background: white;
    border: 1px solid #ddd;
    border-radius: 4px;
    cursor: pointer;
    transition: all 0.2s ease;
    text-align: left;
  }

  .step-item:hover {
    background: #f8f9fa;
    border-color: #bbb;
  }

  .step-item.active {
    background: #667eea;
    color: white;
    border-color: #667eea;
  }

  .step-item.completed {
    background: #e8f5e8;
    border-color: #c3e6c3;
  }

  .step-number {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    background: #f0f0f0;
    border-radius: 50%;
    font-size: 0.7rem;
    font-weight: 600;
    flex-shrink: 0;
  }

  .step-item.active .step-number {
    background: white;
    color: #667eea;
  }

  .step-item.completed .step-number {
    background: #28a745;
    color: white;
  }

  .step-info {
    flex: 1;
    min-width: 0;
  }

  .step-description {
    font-size: 0.8rem;
    font-weight: 500;
  }

  .step-signals {
    font-size: 0.7rem;
    color: #666;
    margin-top: 0.125rem;
  }

  .step-item.active .step-signals {
    color: rgba(255, 255, 255, 0.8);
  }

  .no-steps {
    text-align: center;
    padding: 2rem;
    color: #999;
    font-size: 0.9rem;
  }

  @media (max-width: 768px) {
    .controls {
      flex-direction: column;
      align-items: stretch;
    }

    .playback-controls {
      justify-content: center;
    }

    .speed-control {
      justify-content: center;
    }
  }
</style>
