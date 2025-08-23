<script lang="ts">
  import { onMount } from 'svelte'
  import { ChevronRight, Play, Pause, RotateCcw } from 'lucide-svelte'
  import type { CalculationStep } from '../../types/arithmetic'

  export let steps: CalculationStep[] = []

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
  <div class="calculation-steps">
    <!-- 控制面板 -->
    <div class="controls">
      <div class="playback-controls">
        <button 
          class="control-btn"
          on:click={resetAnimation}
          title="重置"
        >
          <RotateCcw size={16} />
        </button>
        
        <button 
          class="control-btn"
          on:click={previousStep}
          disabled={currentStep === 0}
          title="上一步"
        >
          <ChevronRight size={16} style="transform: rotate(180deg)" />
        </button>
        
        <button 
          class="control-btn primary"
          on:click={isPlaying ? stopAnimation : startAnimation}
          disabled={currentStep >= steps.length - 1 && !isPlaying}
          title={isPlaying ? "暂停" : "播放"}
        >
          {#if isPlaying}
            <Pause size={16} />
          {:else}
            <Play size={16} />
          {/if}
        </button>
        
        <button 
          class="control-btn"
          on:click={nextStep}
          disabled={currentStep >= steps.length - 1}
          title="下一步"
        >
          <ChevronRight size={16} />
        </button>
      </div>

      <div class="speed-control">
        <label for="speed">播放速度:</label>
        <select id="speed" bind:value={animationSpeed} class="select">
          <option value={2000}>慢速 (2秒)</option>
          <option value={1000}>正常 (1秒)</option>
          <option value={500}>快速 (0.5秒)</option>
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
        <h3>步骤 {steps[currentStep].step_number}: {steps[currentStep].description}</h3>
      </div>
      
      <div class="step-content">
        <div class="visualization">
          <h4>可视化:</h4>
          <pre class="visualization-display">{steps[currentStep].visualization}</pre>
        </div>
        
        {#if steps[currentStep].intermediate_result}
          <div class="intermediate-result">
            <h4>中间结果:</h4>
            <div class="result-value">
              {steps[currentStep].intermediate_result}
            </div>
          </div>
        {/if}
      </div>
    </div>

    <!-- 所有步骤概览 -->
    <div class="steps-overview">
      <h4>所有步骤:</h4>
      <div class="steps-list">
        {#each steps as step, index}
          <button
            class="step-item"
            class:active={index === currentStep}
            class:completed={index < currentStep}
            on:click={() => goToStep(index)}
          >
            <div class="step-number">{step.step_number}</div>
            <div class="step-description">{step.description}</div>
          </button>
        {/each}
      </div>
    </div>
  </div>
{:else}
  <div class="no-steps">
    <p>暂无计算步骤</p>
  </div>
{/if}

<style>
  .calculation-steps {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  .controls {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem;
    background: #f8f9fa;
    border-radius: 6px;
    flex-wrap: wrap;
    gap: 1rem;
  }

  .playback-controls {
    display: flex;
    gap: 0.5rem;
  }

  .control-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    border: 1px solid #ddd;
    background: white;
    border-radius: 6px;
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
    font-size: 0.9rem;
    color: #666;
  }

  .speed-control .select {
    min-width: 120px;
  }

  .progress-bar {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .progress-track {
    height: 8px;
    background: #e9ecef;
    border-radius: 4px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: linear-gradient(90deg, #667eea, #764ba2);
    transition: width 0.3s ease;
  }

  .progress-text {
    text-align: center;
    font-size: 0.9rem;
    color: #666;
  }

  .current-step {
    background: white;
    border: 2px solid #667eea;
    border-radius: 8px;
    overflow: hidden;
  }

  .step-header {
    background: #667eea;
    color: white;
    padding: 1rem;
  }

  .step-header h3 {
    margin: 0;
    font-size: 1.1rem;
  }

  .step-content {
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .visualization h4,
  .intermediate-result h4 {
    margin: 0 0 0.5rem 0;
    color: #333;
    font-size: 1rem;
  }

  .visualization-display {
    background: #f8f9fa;
    padding: 1rem;
    border-radius: 4px;
    border: 1px solid #e9ecef;
    font-family: 'Courier New', monospace;
    font-size: 0.9rem;
    line-height: 1.4;
    white-space: pre-wrap;
    overflow-x: auto;
  }

  .result-value {
    background: #e8f5e8;
    color: #2d5a2d;
    padding: 0.75rem;
    border-radius: 4px;
    border: 1px solid #c3e6c3;
    font-family: 'Courier New', monospace;
    font-weight: 600;
  }

  .steps-overview h4 {
    margin: 0 0 1rem 0;
    color: #333;
  }

  .steps-list {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .step-item {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.75rem;
    background: white;
    border: 1px solid #ddd;
    border-radius: 6px;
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
    width: 24px;
    height: 24px;
    background: #f0f0f0;
    border-radius: 50%;
    font-size: 0.8rem;
    font-weight: 600;
  }

  .step-item.active .step-number {
    background: white;
    color: #667eea;
  }

  .step-item.completed .step-number {
    background: #28a745;
    color: white;
  }

  .step-description {
    flex: 1;
    font-size: 0.9rem;
  }

  .no-steps {
    text-align: center;
    padding: 2rem;
    color: #999;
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
